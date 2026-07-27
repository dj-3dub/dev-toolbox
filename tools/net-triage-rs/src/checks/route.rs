use crate::models::{CheckResult, Status};
use std::{net::IpAddr, process::Command, time::Instant};

pub fn check_route(address: Option<IpAddr>) -> CheckResult {
    let started = Instant::now();

    let Some(address) = address else {
        return CheckResult {
            check: "route".into(),
            status: Status::Skip,
            duration_ms: 0,
            message: "No resolved address available".into(),
        };
    };

    match Command::new("ip")
        .args(["route", "get", &address.to_string()])
        .output()
    {
        Ok(output) if output.status.success() => CheckResult {
            check: "route".into(),
            status: Status::Pass,
            duration_ms: started.elapsed().as_millis(),
            message: String::from_utf8_lossy(&output.stdout).trim().to_string(),
        },

        Ok(output) => CheckResult {
            check: "route".into(),
            status: Status::Warn,
            duration_ms: started.elapsed().as_millis(),
            message: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        },

        Err(error) => CheckResult {
            check: "route".into(),
            status: Status::Skip,
            duration_ms: started.elapsed().as_millis(),
            message: format!("Unable to execute ip: {error}"),
        },
    }
}
