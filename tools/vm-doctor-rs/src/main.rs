mod analyzers;
mod checks;
mod cli;
mod compare;
mod docker;
mod executor;
mod health;
mod metrics;
mod models;
mod report;

use anyhow::Result;
use chrono::Local;
use clap::Parser;
use cli::Cli;
use docker::docker_health_summary;
use executor::Executor;
use models::{DoctorReport, Metadata, Severity};
use std::{
    collections::BTreeMap,
    time::{Duration, Instant, SystemTime},
};

fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.compare {
        return compare::compare_latest_reports(&cli.outdir, cli.host.as_deref());
    }

    let started = Instant::now();
    let executor = Executor::new(cli.host.clone(), Duration::from_secs(cli.timeout));

    executor.check_connection()?;

    let os_result = executor.run(". /etc/os-release 2>/dev/null && echo ${ID:-unknown}")?;

    let os_id = if os_result.stdout.is_empty() {
        "unknown".to_string()
    } else {
        os_result.stdout.trim().to_lowercase()
    };

    let is_debian = matches!(os_id.as_str(), "ubuntu" | "debian");
    let is_rhel = matches!(
        os_id.as_str(),
        "rhel" | "centos" | "rocky" | "almalinux" | "fedora"
    );

    let docker_present = executor.command_exists("docker");

    println!("Target: {}", cli.host.as_deref().unwrap_or("localhost"));
    println!("OS: {os_id}");
    println!("Docker present: {docker_present}");
    println!();

    let checks = checks::collect(&executor, checks::SYSTEM_CHECKS)?;

    let docker = if docker_present {
        checks::collect(&executor, checks::DOCKER_CHECKS)?
    } else {
        BTreeMap::new()
    };

    let docker_health = docker_health_summary(&docker);

    let health = health::analyze(&checks, &docker, docker_present, docker_health.as_ref());

    let report = DoctorReport {
        meta: Metadata {
            target: cli.host.unwrap_or_else(|| "localhost".to_string()),
            timestamp: Local::now().format("%Y%m%d_%H%M%S").to_string(),
            os_id,
            is_debian,
            is_rhel,
            docker_present,
        },
        checks,
        docker,
        docker_health,
        health,
    };

    let (text_path, json_path) = report::write_reports(&report, &cli.outdir)?;

    println!();
    println!("Wrote:");
    println!("  {}", text_path.display());
    println!("  {}", json_path.display());

    if let Some(path) = &cli.textfile {
        let metrics = metrics::render(&report, SystemTime::now(), started.elapsed());
        metrics::write_textfile(path, &metrics)?;
        println!("  {}", path.display());
    }

    println!();
    println!("Health Summary");
    println!("--------------");
    println!("Score: {}%", report.health.score);
    println!("PASS:  {}", report.health.pass);
    println!("INFO:  {}", report.health.info);
    println!("WARN:  {}", report.health.warn);
    println!("FAIL:  {}", report.health.fail);

    for finding in &report.health.findings {
        if matches!(finding.severity, Severity::Pass) {
            continue;
        }

        let severity = match finding.severity {
            Severity::Pass => "PASS",
            Severity::Info => "INFO",
            Severity::Warn => "WARN",
            Severity::Fail => "FAIL",
        };

        println!(
            "[{severity}] {}/{}: {}",
            finding.category, finding.name, finding.summary
        );

        if let Some(recommendation) = &finding.recommendation {
            println!("       Recommendation: {recommendation}");
        }
    }

    Ok(())
}
