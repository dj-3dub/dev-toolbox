use crate::models::{CheckResult, Status};
use std::{
    net::SocketAddr,
    time::{Duration, Instant},
};
use tokio::{net::TcpStream, time::timeout};

pub async fn check_tcp(address: Option<SocketAddr>, check_timeout: Duration) -> CheckResult {
    let started = Instant::now();

    let Some(address) = address else {
        return CheckResult {
            check: "tcp".into(),
            status: Status::Skip,
            duration_ms: 0,
            message: "No resolved address available".into(),
        };
    };

    match timeout(check_timeout, TcpStream::connect(address)).await {
        Ok(Ok(_)) => CheckResult {
            check: "tcp".into(),
            status: Status::Pass,
            duration_ms: started.elapsed().as_millis(),
            message: format!("Connected to {address}"),
        },

        Ok(Err(error)) => CheckResult {
            check: "tcp".into(),
            status: Status::Fail,
            duration_ms: started.elapsed().as_millis(),
            message: error.to_string(),
        },

        Err(_) => CheckResult {
            check: "tcp".into(),
            status: Status::Fail,
            duration_ms: started.elapsed().as_millis(),
            message: format!(
                "Connection timed out after {} seconds",
                check_timeout.as_secs()
            ),
        },
    }
}
