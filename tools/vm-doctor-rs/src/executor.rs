use crate::models::CommandResult;
use anyhow::{Context, Result};
use std::process::Command;

#[derive(Debug, Clone)]
pub struct Executor {
    host: Option<String>,
}

impl Executor {
    pub fn new(host: Option<String>) -> Self {
        Self { host }
    }

    pub fn run(&self, command: &str) -> Result<CommandResult> {
        let output = if let Some(host) = &self.host {
            Command::new("ssh")
                .args([
                    "-o",
                    "BatchMode=yes",
                    "-o",
                    "StrictHostKeyChecking=accept-new",
                    host,
                    command,
                ])
                .output()
                .with_context(|| format!("failed to execute SSH command: {command}"))?
        } else {
            Command::new("bash")
                .args(["-lc", command])
                .output()
                .with_context(|| format!("failed to execute command: {command}"))?
        };

        Ok(CommandResult {
            cmd: command.to_string(),
            rc: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&output.stdout).trim().to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        })
    }

    pub fn command_exists(&self, command: &str) -> bool {
        self.run(&format!("command -v {command} >/dev/null 2>&1"))
            .map(|result| result.rc == 0)
            .unwrap_or(false)
    }
}
