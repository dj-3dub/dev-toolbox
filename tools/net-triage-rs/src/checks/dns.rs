use crate::models::{CheckResult, Status};
use std::{
    net::IpAddr,
    time::{Duration, Instant},
};
use tokio::{net::lookup_host, time::timeout};

pub async fn check_dns(
    target: &str,
    port: u16,
    check_timeout: Duration,
) -> (Vec<IpAddr>, CheckResult) {
    let started = Instant::now();

    let lookup = timeout(check_timeout, lookup_host((target, port))).await;

    match lookup {
        Ok(Ok(results)) => {
            let mut addresses: Vec<IpAddr> = results.map(|address| address.ip()).collect();

            addresses.sort();
            addresses.dedup();

            if addresses.is_empty() {
                (
                    addresses,
                    CheckResult {
                        check: "dns".into(),
                        status: Status::Fail,
                        duration_ms: started.elapsed().as_millis(),
                        message: "DNS lookup returned no addresses".into(),
                    },
                )
            } else {
                let message = addresses
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");

                (
                    addresses,
                    CheckResult {
                        check: "dns".into(),
                        status: Status::Pass,
                        duration_ms: started.elapsed().as_millis(),
                        message,
                    },
                )
            }
        }

        Ok(Err(error)) => (
            Vec::new(),
            CheckResult {
                check: "dns".into(),
                status: Status::Fail,
                duration_ms: started.elapsed().as_millis(),
                message: error.to_string(),
            },
        ),

        Err(_) => (
            Vec::new(),
            CheckResult {
                check: "dns".into(),
                status: Status::Fail,
                duration_ms: started.elapsed().as_millis(),
                message: format!(
                    "DNS lookup timed out after {} seconds",
                    check_timeout.as_secs()
                ),
            },
        ),
    }
}
