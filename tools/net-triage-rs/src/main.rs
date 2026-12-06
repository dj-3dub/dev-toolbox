mod checks;
mod cli;
mod models;
mod report;

use crate::{
    checks::{
        dns::check_dns, http::check_http, mtr::check_mtr, route::check_route, tcp::check_tcp,
    },
    cli::{Cli, OutputFormat},
    models::{CheckResult, Report, Status},
    report::print_text_report,
};
use clap::Parser;
use std::{net::SocketAddr, time::Duration};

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
    let http_future = check_http(&cli.target, cli.port, cli.http, check_timeout);

    let (tcp_result, http_result) = tokio::join!(tcp_future, http_future);

    let route_result = check_route(addresses.first().copied(), check_timeout);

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
