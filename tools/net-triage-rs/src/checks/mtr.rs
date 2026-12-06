use crate::models::{CheckResult, Status};
use std::time::Duration;
use toolbox_core::exec;

/// Probe count sent by `mtr -c`.
const MTR_CYCLES: &str = "5";

/// mtr sends one probe round per second, and slow or lossy paths take longer,
/// so it gets a fixed allowance rather than the per-check timeout.
const MTR_TIMEOUT: Duration = Duration::from_secs(30);

pub fn check_mtr(target: &str) -> CheckResult {
    match exec::run("mtr", &["-rwbc", MTR_CYCLES, target], MTR_TIMEOUT) {
        Ok(output) => CheckResult {
            check: "mtr".into(),
            status: if output.success() {
                Status::Pass
            } else {
                Status::Warn
            },
            duration_ms: output.duration.as_millis(),
            message: if output.success() {
                output.stdout.trim().to_string()
            } else {
                output.stderr.trim().to_string()
            },
        },

        Err(error) if error.kind() == std::io::ErrorKind::NotFound => CheckResult {
            check: "mtr".into(),
            status: Status::Skip,
            duration_ms: 0,
            message: "mtr is not installed".into(),
        },

        Err(error) => CheckResult {
            check: "mtr".into(),
            status: Status::Warn,
            duration_ms: 0,
            message: error.to_string(),
        },
    }
}
