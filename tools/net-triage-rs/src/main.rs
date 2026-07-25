use clap::{Parser, ValueEnum};
use serde::Serialize;
use std::{
    net::{IpAddr, SocketAddr},
    process::Command,
    time::{Duration, Instant},
};
use tokio::{
    net::{lookup_host, TcpStream},
    time::timeout,
};

#[derive(Debug, Parser)]
#[command(
    name = "net-triage",
    version,
    about = "Run structured network diagnostics against a target"
)]
struct Cli {
    /// Hostname or IP address to inspect.
    target: String,

    /// TCP port to test.
    #[arg(short, long, default_value_t = 443)]
    port: u16,

    /// Output format.
    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    format: OutputFormat,

    /// Per-check timeout in seconds.
    #[arg(long, default_value_t = 5)]
    timeout: u64,

    /// Skip the external MTR path-quality check.
    #[arg(long)]
    no_mtr: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum OutputFormat {
    Text,
    Json,
}

#[derive(Debug, Serialize)]
struct CheckResult {
    check: String,
    status: Status,
    duration_ms: u128,
    message: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
enum Status {
    Pass,
    Warn,
    Fail,
    Skip,
}

#[derive(Debug, Serialize)]
struct Report {
    target: String,
    port: u16,
    resolved_addresses: Vec<IpAddr>,
    checks: Vec<CheckResult>,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let check_timeout = Duration::from_secs(cli.timeout);

    let (addresses, dns_result) = check_dns(&cli.target, cli.port, check_timeout).await;

    let tcp_target = addresses
        .first()
        .copied()
        .map(|ip| SocketAddr::new(ip, cli.port));

    let tcp_future = check_tcp(tcp_target, check_timeout);
    let http_future = check_http(&cli.target, cli.port, check_timeout);

    let (tcp_result, http_result) = tokio::join!(tcp_future, http_future);

    let route_result = check_route(addresses.first().copied());
    let mtr_result = if cli.no_mtr {
        CheckResult {
            check: "mtr".into(),
            status: Status::Skip,
            duration_ms: 0,
            message: "MTR check disabled".into(),
        }
    } else {
        check_mtr(&cli.target)
    };

    let checks = vec![
        dns_result,
        route_result,
        tcp_result,
        http_result,
        mtr_result,
    ];

    let report = Report {
        target: cli.target,
        port: cli.port,
        resolved_addresses: addresses,
        checks,
    };

    match cli.format {
        OutputFormat::Text => print_text_report(&report),
        OutputFormat::Json => match serde_json::to_string_pretty(&report) {
            Ok(json) => println!("{json}"),
            Err(error) => {
                eprintln!("Failed to serialize report: {error}");
                std::process::exit(2);
            }
        },
    }

    if report
        .checks
        .iter()
        .any(|result| matches!(result.status, Status::Fail))
    {
        std::process::exit(1);
    }
}

async fn check_dns(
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
                message: format!("DNS lookup timed out after {} seconds", check_timeout.as_secs()),
            },
        ),
    }
}

async fn check_tcp(
    address: Option<SocketAddr>,
    check_timeout: Duration,
) -> CheckResult {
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
            message: format!("Connection timed out after {} seconds", check_timeout.as_secs()),
        },
    }
}

async fn check_http(
    target: &str,
    port: u16,
    check_timeout: Duration,
) -> CheckResult {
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

fn check_route(address: Option<IpAddr>) -> CheckResult {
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

fn check_mtr(target: &str) -> CheckResult {
    let started = Instant::now();

    match Command::new("mtr")
        .args(["-rwbc", "5", target])
        .output()
    {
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

fn print_text_report(report: &Report) {
    println!("=========================================");
    println!(
        " NETWORK TRIAGE REPORT: {}:{}",
        report.target, report.port
    );
    println!("=========================================");

    for result in &report.checks {
        let symbol = match result.status {
            Status::Pass => "PASS",
            Status::Warn => "WARN",
            Status::Fail => "FAIL",
            Status::Skip => "SKIP",
        };

        println!(
            "{symbol:<4}  {:<8} {:>6} ms  {}",
            result.check, result.duration_ms, result.message
        );
    }

    println!("=========================================");
}
