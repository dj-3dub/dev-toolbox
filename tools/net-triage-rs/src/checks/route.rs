use crate::models::{CheckResult, Status};
use std::{net::IpAddr, time::Duration};
use toolbox_core::exec;

pub fn check_route(address: Option<IpAddr>, check_timeout: Duration) -> CheckResult {
    let Some(address) = address else {
        return CheckResult {
            check: "route".into(),
            status: Status::Skip,
            duration_ms: 0,
            message: "No resolved address available".into(),
        };
    };

    match exec::run("ip", &["route", "get", &address.to_string()], check_timeout) {
        Ok(output) => CheckResult {
            check: "route".into(),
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

        Err(error) => CheckResult {
            check: "route".into(),
            status: Status::Skip,
            duration_ms: 0,
            message: format!("Unable to execute ip: {error}"),
        },
    }
}
