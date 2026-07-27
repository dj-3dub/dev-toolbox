use crate::models::{CheckResult, Status};
use std::{process::Command, time::Instant};

pub fn check_mtr(target: &str) -> CheckResult {
    let started = Instant::now();

    match Command::new("mtr").args(["-rwbc", "5", target]).output() {
        Ok(output) if output.status.success() => CheckResult {
            check: "mtr".into(),
            status: Status::Pass,
            duration_ms: started.elapsed().as_millis(),
            message: String::from_utf8_lossy(&output.stdout).trim().to_string(),
        },

        Ok(output) => CheckResult {
            check: "mtr".into(),
            status: Status::Warn,
            duration_ms: started.elapsed().as_millis(),
            message: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        },

        Err(error) if error.kind() == std::io::ErrorKind::NotFound => CheckResult {
            check: "mtr".into(),
            status: Status::Skip,
            duration_ms: started.elapsed().as_millis(),
            message: "mtr is not installed".into(),
        },

        Err(error) => CheckResult {
            check: "mtr".into(),
            status: Status::Warn,
            duration_ms: started.elapsed().as_millis(),
            message: error.to_string(),
        },
    }
}
