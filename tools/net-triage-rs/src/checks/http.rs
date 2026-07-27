use crate::models::{CheckResult, Status};
use std::time::{Duration, Instant};

pub async fn check_http(target: &str, port: u16, check_timeout: Duration) -> CheckResult {
    let started = Instant::now();

    let scheme = if port == 443 { "https" } else { "http" };

    let url = if (scheme == "https" && port == 443) || (scheme == "http" && port == 80) {
        format!("{scheme}://{target}")
    } else {
        format!("{scheme}://{target}:{port}")
    };

    let client = match reqwest::Client::builder()
        .timeout(check_timeout)
        .redirect(reqwest::redirect::Policy::limited(5))
        .build()
    {
        Ok(client) => client,

        Err(error) => {
            return CheckResult {
                check: "http".into(),
                status: Status::Fail,
                duration_ms: started.elapsed().as_millis(),
                message: error.to_string(),
            };
        }
    };

    match client.head(&url).send().await {
        Ok(response) => {
            let status = response.status();

            CheckResult {
                check: "http".into(),
                status: if status.is_success() || status.is_redirection() {
                    Status::Pass
                } else {
                    Status::Warn
                },
                duration_ms: started.elapsed().as_millis(),
                message: format!("{url} returned {status}"),
            }
        }

        Err(error) => CheckResult {
            check: "http".into(),
            status: Status::Fail,
            duration_ms: started.elapsed().as_millis(),
            message: error.to_string(),
        },
    }
}
