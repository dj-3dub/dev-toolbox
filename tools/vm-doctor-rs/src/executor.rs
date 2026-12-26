use crate::models::CommandResult;
use anyhow::{Context, Result, bail};
use std::time::Duration;
use toolbox_core::exec;

#[derive(Debug, Clone)]
pub struct Executor {
    host: Option<String>,
    timeout: Duration,
}

impl Executor {
    pub fn new(host: Option<String>, timeout: Duration) -> Self {
        Self { host, timeout }
    }

    pub fn run(&self, command: &str) -> Result<CommandResult> {
        let output = if let Some(host) = &self.host {
            exec::run(
                "ssh",
                &[
                    "-o",
                    "BatchMode=yes",
                    "-o",
                    "StrictHostKeyChecking=accept-new",
                    host,
                    command,
                ],
                self.timeout,
            )
            .with_context(|| format!("failed to execute SSH command: {command}"))?
        } else {
            exec::run("bash", &["-lc", command], self.timeout)
                .with_context(|| format!("failed to execute command: {command}"))?
        };

        Ok(CommandResult {
            cmd: command.to_string(),
            rc: output.rc,
            stdout: output.stdout.trim().to_string(),
            stderr: output.stderr.trim().to_string(),
        })
    }

    /// Fail early if the remote host cannot be reached, rather than running
    /// every check against it and scoring the failures. ssh reserves exit
    /// code 255 for its own errors.
    pub fn check_connection(&self) -> Result<()> {
        let Some(host) = &self.host else {
            return Ok(());
        };

        let result = self.run("true")?;
        if matches!(result.rc, 255 | exec::TIMEOUT_EXIT_CODE) {
            bail!("cannot connect to {host}: {}", result.stderr);
        }

        Ok(())
    }

    pub fn command_exists(&self, command: &str) -> bool {
        self.run(&format!("command -v {command} >/dev/null 2>&1"))
            .map(|result| result.rc == 0)
            .unwrap_or(false)
    }
}
