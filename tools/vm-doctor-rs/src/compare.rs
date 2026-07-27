use crate::models::{DoctorReport, Finding, Severity};
use anyhow::{Context, Result, bail};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

pub fn compare_latest_reports(report_dir: &Path) -> Result<()> {
    let reports = newest_json_reports(report_dir)?;

    if reports.len() < 2 {
        bail!(
            "At least two JSON reports are required in {}",
            report_dir.display()
        );
    }

    let previous_path = &reports[1];
    let current_path = &reports[0];

    let previous = read_report(previous_path)?;
    let current = read_report(current_path)?;

    println!("VM Doctor Report Comparison");
    println!("===========================");
    println!();
    println!("Previous: {}", previous_path.display());
    println!("Current:  {}", current_path.display());
    println!();

    print_score_change(&previous, &current);
    print_finding_changes(&previous, &current);

    Ok(())
}

fn newest_json_reports(report_dir: &Path) -> Result<Vec<PathBuf>> {
    let mut reports = fs::read_dir(report_dir)
        .with_context(|| format!("Unable to read report directory {}", report_dir.display()))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension().and_then(|value| value.to_str()) == Some("json")
                && path
                    .file_name()
                    .and_then(|value| value.to_str())
                    .is_some_and(|name| name.starts_with("vm_doctor_"))
        })
        .collect::<Vec<_>>();

    reports.sort_by(|left, right| right.file_name().cmp(&left.file_name()));
    reports.truncate(2);

    Ok(reports)
}

fn read_report(path: &Path) -> Result<DoctorReport> {
    let contents =
        fs::read_to_string(path).with_context(|| format!("Unable to read {}", path.display()))?;

    serde_json::from_str(&contents).with_context(|| format!("Unable to parse {}", path.display()))
}

fn print_score_change(previous: &DoctorReport, current: &DoctorReport) {
    let previous_score = previous.health.score as i16;
    let current_score = current.health.score as i16;
    let delta = current_score - previous_score;

    println!("Health Score");
    println!("------------");
    println!(
        "{} -> {} ({})",
        previous_score,
        current_score,
        signed_number(delta)
    );
    println!();
}

fn print_finding_changes(previous: &DoctorReport, current: &DoctorReport) {
    let previous_findings = finding_map(&previous.health.findings);
    let current_findings = finding_map(&current.health.findings);

    let mut changes = Vec::new();

    for (key, current_finding) in &current_findings {
        match previous_findings.get(key) {
            None => changes.push(format!(
                "NEW      [{}] {}: {}",
                severity_name(&current_finding.severity),
                key,
                current_finding.summary
            )),
            Some(previous_finding)
                if severity_rank(&previous_finding.severity)
                    != severity_rank(&current_finding.severity) =>
            {
                changes.push(format!(
                    "SEVERITY {}: {} -> {}",
                    key,
                    severity_name(&previous_finding.severity),
                    severity_name(&current_finding.severity)
                ));
            }
            Some(previous_finding) if previous_finding.summary != current_finding.summary => {
                changes.push(format!(
                    "CHANGED  {}: {} -> {}",
                    key, previous_finding.summary, current_finding.summary
                ));
            }
            _ => {}
        }
    }

    for (key, previous_finding) in &previous_findings {
        if !current_findings.contains_key(key) {
            changes.push(format!(
                "RESOLVED [{}] {}: {}",
                severity_name(&previous_finding.severity),
                key,
                previous_finding.summary
            ));
        }
    }

    println!("Finding Changes");
    println!("---------------");

    if changes.is_empty() {
        println!("No finding changes detected.");
    } else {
        for change in changes {
            println!("{change}");
        }
    }

    println!();
}

fn finding_map(findings: &[Finding]) -> BTreeMap<String, &Finding> {
    findings
        .iter()
        .map(|finding| (format!("{}/{}", finding.category, finding.name), finding))
        .collect()
}

fn severity_rank(severity: &Severity) -> u8 {
    match severity {
        Severity::Pass => 0,
        Severity::Info => 1,
        Severity::Warn => 2,
        Severity::Fail => 3,
    }
}

fn severity_name(severity: &Severity) -> &'static str {
    match severity {
        Severity::Pass => "PASS",
        Severity::Info => "INFO",
        Severity::Warn => "WARN",
        Severity::Fail => "FAIL",
    }
}

fn signed_number(value: i16) -> String {
    if value > 0 {
        format!("+{value}")
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::signed_number;

    #[test]
    fn formats_signed_score_changes() {
        assert_eq!(signed_number(5), "+5");
        assert_eq!(signed_number(0), "0");
        assert_eq!(signed_number(-5), "-5");
    }
}
