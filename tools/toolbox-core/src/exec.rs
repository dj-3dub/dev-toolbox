//! Run external commands with a hard timeout.
//!
//! Each command runs in its own process group so a timeout can kill the
//! whole tree (`bash -c 'sudo find / ...'`), not just the direct child.
//! Because a separate process group no longer receives the terminal's
//! Ctrl-C, SIGINT/SIGTERM/SIGHUP are forwarded to every running command
//! before the tool itself exits.

use std::{
    io::{self, Read},
    os::unix::process::{CommandExt, ExitStatusExt},
    process::{Command, ExitStatus, Stdio},
    sync::{
        Once,
        atomic::{AtomicI32, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

/// Exit code reported for a command killed by its timeout, matching
/// coreutils `timeout(1)`.
pub const TIMEOUT_EXIT_CODE: i32 = 124;

/// How long to wait for output after the command is gone. Only matters when
/// a background descendant escaped the process group and holds the pipe.
const OUTPUT_GRACE: Duration = Duration::from_secs(1);

#[derive(Debug, Clone)]
pub struct CommandOutput {
    /// Exit code; `128 + signal` if killed by a signal, or
    /// [`TIMEOUT_EXIT_CODE`] if the timeout fired.
    pub rc: i32,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    pub duration: Duration,
}

impl CommandOutput {
    pub fn success(&self) -> bool {
        self.rc == 0
    }
}

/// Run `program` with `args`, killing it (and anything it started) once
/// `timeout` elapses. Returns an error only if the program cannot be
/// started; check `err.kind() == NotFound` for a missing binary.
pub fn run(program: &str, args: &[&str], timeout: Duration) -> io::Result<CommandOutput> {
    install_signal_forwarding();

    let started = Instant::now();

    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()?;

    // The child leads its own process group, so its pid is the group id.
    let pgid = child.id() as i32;
    let _registration = ActiveGroup::register(pgid);

    let stdout = spawn_reader(child.stdout.take());
    let stderr = spawn_reader(child.stderr.take());

    let mut poll = Duration::from_millis(1);
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break Some(status);
        }

        if started.elapsed() >= timeout {
            kill_group(pgid);
            let _ = child.wait();
            break None;
        }

        thread::sleep(poll.min(timeout.saturating_sub(started.elapsed())));
        poll = (poll * 2).min(Duration::from_millis(50));
    };

    // Stop anything the command left running in its group, so the pipes close.
    kill_group(pgid);

    let output_deadline = Instant::now() + OUTPUT_GRACE;
    let stdout = collect(stdout, output_deadline);
    let mut stderr = collect(stderr, output_deadline);

    let timed_out = status.is_none();
    if timed_out {
        if !stderr.is_empty() {
            stderr.push('\n');
        }
        stderr.push_str(&format!(
            "command timed out after {}s and was killed",
            timeout.as_secs_f64()
        ));
    }

    Ok(CommandOutput {
        rc: status.map_or(TIMEOUT_EXIT_CODE, exit_code),
        stdout,
        stderr,
        timed_out,
        duration: started.elapsed(),
    })
}

/// Run `script` with `bash -c`.
pub fn run_shell(script: &str, timeout: Duration) -> io::Result<CommandOutput> {
    run("bash", &["-c", script], timeout)
}

fn exit_code(status: ExitStatus) -> i32 {
    status
        .code()
        .or_else(|| status.signal().map(|signal| 128 + signal))
        .unwrap_or(-1)
}

type Reader = Option<mpsc::Receiver<Vec<u8>>>;

fn spawn_reader(pipe: Option<impl Read + Send + 'static>) -> Reader {
    let mut pipe = pipe?;
    let (sender, receiver) = mpsc::channel();

    thread::spawn(move || {
        let mut buffer = Vec::new();
        let _ = pipe.read_to_end(&mut buffer);
        let _ = sender.send(buffer);
    });

    Some(receiver)
}

fn collect(reader: Reader, deadline: Instant) -> String {
    let bytes = reader
        .and_then(|receiver| {
            receiver
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .ok()
        })
        .unwrap_or_default();

    String::from_utf8_lossy(&bytes).into_owned()
}

fn kill_group(pgid: i32) {
    // SAFETY: kill(2) has no memory-safety preconditions. A negative pid
    // targets the process group; ESRCH (already gone) is fine to ignore.
    unsafe {
        libc::kill(-pgid, libc::SIGKILL);
    }
}

// ---------------------------------------------------------------------------
// Signal forwarding
// ---------------------------------------------------------------------------

/// Process groups of commands currently running. Fixed-size and atomic so
/// the signal handler can read it without locking.
static ACTIVE_GROUPS: [AtomicI32; 32] = [const { AtomicI32::new(0) }; 32];

struct ActiveGroup(Option<&'static AtomicI32>);

impl ActiveGroup {
    fn register(pgid: i32) -> Self {
        let slot = ACTIVE_GROUPS.iter().find(|slot| {
            slot.compare_exchange(0, pgid, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
        });

        Self(slot)
    }
}

impl Drop for ActiveGroup {
    fn drop(&mut self) {
        if let Some(slot) = self.0 {
            slot.store(0, Ordering::SeqCst);
        }
    }
}

extern "C" fn forward_and_exit(signal: libc::c_int) {
    for slot in &ACTIVE_GROUPS {
        let pgid = slot.load(Ordering::SeqCst);
        if pgid > 0 {
            kill_group(pgid);
        }
    }

    // SAFETY: signal(2) and raise(3) are async-signal-safe. Restore the
    // default action and re-raise so the process exits with the usual status.
    unsafe {
        libc::signal(signal, libc::SIG_DFL);
        libc::raise(signal);
    }
}

fn install_signal_forwarding() {
    static INSTALL: Once = Once::new();

    INSTALL.call_once(|| {
        for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
            // SAFETY: the handler only performs async-signal-safe operations
            // (atomic loads, kill, signal, raise).
            unsafe {
                libc::signal(
                    signal,
                    forward_and_exit as extern "C" fn(libc::c_int) as libc::sighandler_t,
                );
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: Duration = Duration::from_secs(10);

    #[test]
    fn captures_stdout_stderr_and_exit_code() {
        let output = run_shell("echo out; echo err >&2; exit 3", LONG).unwrap();

        assert_eq!(output.rc, 3);
        assert_eq!(output.stdout, "out\n");
        assert_eq!(output.stderr, "err\n");
        assert!(!output.timed_out);
        assert!(!output.success());
    }

    #[test]
    fn missing_program_is_not_found() {
        let error = run("definitely-not-a-real-binary-xyz", &[], LONG).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn timeout_kills_the_whole_process_group() {
        // The background sleep would keep stdout open (and the test waiting)
        // if only bash were killed.
        let output = run_shell("sleep 30 & sleep 30", Duration::from_millis(200)).unwrap();

        assert!(output.timed_out);
        assert_eq!(output.rc, TIMEOUT_EXIT_CODE);
        assert!(output.stderr.contains("timed out"));
        assert!(output.duration < Duration::from_secs(3), "{output:?}");
    }

    #[test]
    fn large_output_does_not_deadlock() {
        let output = run_shell("head -c 2000000 /dev/zero | tr '\\0' x", LONG).unwrap();

        assert!(output.success());
        assert_eq!(output.stdout.len(), 2_000_000);
    }

    #[test]
    fn reports_signal_deaths() {
        let output = run_shell("kill -TERM $$", LONG).unwrap();
        assert_eq!(output.rc, 128 + libc::SIGTERM);
    }
}
