use crate::models::{CommandResult, DoctorReport};
use anyhow::{Context, Result};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn section(title: &str, result: &CommandResult) -> String {
    let mut output = vec![format!("\n== {title} ==")];

    if !result.stdout.is_empty() {
        output.push(result.stdout.clone());
    }

    if !result.stderr.is_empty() {
        output.push(format!("\n-- stderr --\n{}", result.stderr));
    }

    output.push(format!("\n(rc={})", result.rc));
    output.join("\n")
}

/// Make a target usable in a report filename (`user@host:port` -> `user_host_port`).
pub fn safe_target(target: &str) -> String {
    target.replace(['@', ':', '/'], "_")
}

pub fn write_reports(report: &DoctorReport, outdir: &Path) -> Result<(PathBuf, PathBuf)> {
    fs::create_dir_all(outdir).with_context(|| format!("failed to create {}", outdir.display()))?;

    let basename = format!(
        "vm_doctor_{}_{}",
        safe_target(&report.meta.target),
        report.meta.timestamp
    );

    let json_path = outdir.join(format!("{basename}.json"));
    let text_path = outdir.join(format!("{basename}.txt"));

    fs::write(&json_path, serde_json::to_string_pretty(report)?)
        .with_context(|| format!("failed to write {}", json_path.display()))?;

    let mut lines = Vec::new();

    lines.push(format!(
        "VM DOCTOR REPORT: {} @ {}",
        report.meta.target, report.meta.timestamp
    ));

    lines.push(format!(
        "docker_present={} os_id={}",
        report.meta.docker_present, report.meta.os_id
    ));

    lines.push("\n== health_summary ==".to_string());
    lines.push(format!("score={}", report.health.score));
    lines.push(format!("pass={}", report.health.pass));
    lines.push(format!("info={}", report.health.info));
    lines.push(format!("warn={}", report.health.warn));
    lines.push(format!("fail={}", report.health.fail));

    lines.push("\nFindings:".to_string());

    for finding in &report.health.findings {
        let severity = match finding.severity {
            crate::models::Severity::Pass => "PASS",
            crate::models::Severity::Info => "INFO",
            crate::models::Severity::Warn => "WARN",
            crate::models::Severity::Fail => "FAIL",
        };

        lines.push(format!(
            "  [{severity}] {}/{}: {}",
            finding.category, finding.name, finding.summary
        ));

        if let Some(recommendation) = &finding.recommendation {
            lines.push(format!("         Recommendation: {recommendation}"));
        }
    }

    for (name, result) in &report.checks {
        lines.push(section(name, result));
    }

    for (name, result) in &report.docker {
        lines.push(section(&format!("docker/{name}"), result));
    }

    if let Some(health) = &report.docker_health {
        lines.push("\n== docker/health_summary ==".to_string());
        lines.push(format!("build_cache={}", health.build_cache_human));
        lines.push(format!("exited_containers={}", health.exited_containers));

        lines.push("\nLarge images:".to_string());

        if health.large_images.is_empty() {
            lines.push("  - none".to_string());
        } else {
            for image in &health.large_images {
                lines.push(format!("  - {} ({})", image.image, image.size));
            }
        }

        lines.push("\nWarnings:".to_string());

        if health.warnings.is_empty() {
            lines.push("  - none".to_string());
        } else {
            for warning in &health.warnings {
                lines.push(format!("  - {warning}"));
            }
        }
    }

    fs::write(&text_path, lines.join("\n") + "\n")
        .with_context(|| format!("failed to write {}", text_path.display()))?;

    Ok((text_path, json_path))
}
