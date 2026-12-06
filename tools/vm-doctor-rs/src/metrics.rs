//! Prometheus text-format output for node-exporter's textfile collector.
//!
//! Run vm-doctor with `--textfile /var/lib/node_exporter/textfile/vm_doctor.prom`
//! and point node-exporter at that directory with
//! `--collector.textfile.directory`.

use crate::models::{CommandResult, DoctorReport, Severity};
use anyhow::{Context, Result};
use std::{
    collections::BTreeMap,
    fmt::Write as _,
    fs,
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// Numeric severity, so alerts and panels can use `>= 2` (warn or worse).
fn severity_value(severity: &Severity) -> u8 {
    match severity {
        Severity::Pass => 0,
        Severity::Info => 1,
        Severity::Warn => 2,
        Severity::Fail => 3,
    }
}

fn severity_label(severity: &Severity) -> &'static str {
    match severity {
        Severity::Pass => "pass",
        Severity::Info => "info",
        Severity::Warn => "warn",
        Severity::Fail => "fail",
    }
}

/// Escape a label value per the Prometheus text exposition format.
fn escape(value: &str) -> String {
    value
        .replace('\\', r"\\")
        .replace('"', r#"\""#)
        .replace('\n', r"\n")
}

fn labels(pairs: &[(&str, &str)]) -> String {
    let inner = pairs
        .iter()
        .map(|(key, value)| format!("{key}=\"{}\"", escape(value)))
        .collect::<Vec<_>>()
        .join(",");

    format!("{{{inner}}}")
}

struct Family<'a> {
    out: &'a mut String,
}

impl<'a> Family<'a> {
    fn new(out: &'a mut String, name: &str, help: &str) -> Self {
        let _ = writeln!(out, "# HELP {name} {help}");
        let _ = writeln!(out, "# TYPE {name} gauge");
        Self { out }
    }

    fn sample(&mut self, name: &str, pairs: &[(&str, &str)], value: impl std::fmt::Display) {
        let _ = writeln!(self.out, "{name}{} {value}", labels(pairs));
    }
}

/// Render the report as Prometheus metrics.
pub fn render(report: &DoctorReport, finished_at: SystemTime, duration: Duration) -> String {
    let target = report.meta.target.as_str();
    let mut out = String::new();

    let name = "vm_doctor_info";
    Family::new(&mut out, name, "vm-doctor run metadata; always 1.").sample(
        name,
        &[
            ("target", target),
            ("os_id", &report.meta.os_id),
            ("version", env!("CARGO_PKG_VERSION")),
        ],
        1,
    );

    let name = "vm_doctor_health_score";
    Family::new(&mut out, name, "Health score from 0 (worst) to 100.").sample(
        name,
        &[("target", target)],
        report.health.score,
    );

    let name = "vm_doctor_findings";
    let mut family = Family::new(&mut out, name, "Number of findings by severity.");
    for (severity, count) in [
        ("pass", report.health.pass),
        ("info", report.health.info),
        ("warn", report.health.warn),
        ("fail", report.health.fail),
    ] {
        family.sample(name, &[("target", target), ("severity", severity)], count);
    }

    // Findings can repeat a category/name pair; keep the most severe so each
    // series is unique.
    let mut findings: BTreeMap<(&str, &str), &Severity> = BTreeMap::new();
    for finding in &report.health.findings {
        let key = (finding.category.as_str(), finding.name.as_str());
        let entry = findings.entry(key).or_insert(&finding.severity);
        if severity_value(&finding.severity) > severity_value(entry) {
            *entry = &finding.severity;
        }
    }

    let name = "vm_doctor_finding_severity";
    let mut family = Family::new(
        &mut out,
        name,
        "Severity of each finding: 0=pass, 1=info, 2=warn, 3=fail.",
    );
    for ((category, finding), severity) in &findings {
        family.sample(
            name,
            &[
                ("target", target),
                ("category", category),
                ("name", finding),
                ("severity", severity_label(severity)),
            ],
            severity_value(severity),
        );
    }

    let name = "vm_doctor_check_exit_code";
    let mut family = Family::new(
        &mut out,
        name,
        "Exit code of each collection command (124 = timed out).",
    );
    let groups: [(&str, &BTreeMap<String, CommandResult>); 2] =
        [("system", &report.checks), ("docker", &report.docker)];
    for (group, checks) in groups {
        for (check, result) in checks {
            family.sample(
                name,
                &[("target", target), ("group", group), ("check", check)],
                result.rc,
            );
        }
    }

    let name = "vm_doctor_last_run_timestamp_seconds";
    let finished = finished_at
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    Family::new(&mut out, name, "Unix time the last run finished.").sample(
        name,
        &[("target", target)],
        finished,
    );

    let name = "vm_doctor_run_duration_seconds";
    Family::new(&mut out, name, "Wall-clock duration of the last run.").sample(
        name,
        &[("target", target)],
        format!("{:.3}", duration.as_secs_f64()),
    );

    out
}

/// Write metrics atomically: node-exporter must never read a partial file.
/// The temporary name does not end in `.prom`, so it is never collected.
pub fn write_textfile(path: &Path, contents: &str) -> Result<()> {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .with_context(|| format!("invalid textfile path {}", path.display()))?;

    let directory = path.parent().unwrap_or_else(|| Path::new("."));
    let directory = if directory.as_os_str().is_empty() {
        Path::new(".")
    } else {
        directory
    };
    fs::create_dir_all(directory)
        .with_context(|| format!("failed to create {}", directory.display()))?;

    let temporary = directory.join(format!(".{file_name}.tmp"));
    fs::write(&temporary, contents)
        .with_context(|| format!("failed to write {}", temporary.display()))?;
    fs::rename(&temporary, path)
        .with_context(|| format!("failed to move metrics into {}", path.display()))?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Finding, HealthSummary, Metadata};

    fn finding(category: &str, name: &str, severity: Severity) -> Finding {
        Finding {
            category: category.into(),
            name: name.into(),
            severity,
            summary: String::new(),
            recommendation: None,
        }
    }

    fn result(rc: i32) -> CommandResult {
        CommandResult {
            cmd: String::new(),
            rc,
            stdout: String::new(),
            stderr: String::new(),
        }
    }

    fn report() -> DoctorReport {
        DoctorReport {
            meta: Metadata {
                target: "tim@web\"01".into(),
                timestamp: "20261206_120000".into(),
                os_id: "ubuntu".into(),
                is_debian: true,
                is_rhel: false,
                docker_present: true,
            },
            checks: BTreeMap::from([("df".into(), result(0)), ("du_root".into(), result(124))]),
            docker: BTreeMap::from([("docker_ps".into(), result(1))]),
            docker_health: None,
            health: HealthSummary {
                score: 80,
                pass: 1,
                info: 0,
                warn: 1,
                fail: 1,
                findings: vec![
                    finding("filesystem", "root", Severity::Pass),
                    finding("memory", "swap", Severity::Warn),
                    finding("memory", "swap", Severity::Fail),
                ],
            },
        }
    }

    fn render_test() -> String {
        render(
            &report(),
            UNIX_EPOCH + Duration::from_secs(1_800_000_000),
            Duration::from_millis(12_345),
        )
    }

    #[test]
    fn renders_scores_findings_and_checks() {
        let text = render_test();
        let target = r#"target="tim@web\"01""#;

        for expected in [
            format!("vm_doctor_health_score{{{target}}} 80"),
            format!(r#"vm_doctor_findings{{{target},severity="fail"}} 1"#),
            format!(r#"vm_doctor_check_exit_code{{{target},group="system",check="du_root"}} 124"#),
            format!(r#"vm_doctor_check_exit_code{{{target},group="docker",check="docker_ps"}} 1"#),
            format!("vm_doctor_last_run_timestamp_seconds{{{target}}} 1800000000"),
            format!("vm_doctor_run_duration_seconds{{{target}}} 12.345"),
        ] {
            assert!(text.contains(&expected), "missing {expected}\n{text}");
        }
    }

    #[test]
    fn duplicate_findings_keep_the_most_severe() {
        let text = render_test();
        let swap = text
            .lines()
            .filter(|line| line.starts_with("vm_doctor_finding_severity{") && line.contains("swap"))
            .collect::<Vec<_>>();

        assert_eq!(swap.len(), 1, "{swap:?}");
        assert!(swap[0].ends_with(r#"severity="fail"} 3"#), "{}", swap[0]);
    }

    #[test]
    fn every_family_has_help_and_type() {
        let text = render_test();
        let families = text
            .lines()
            .filter(|line| !line.starts_with('#'))
            .map(|line| line.split(['{', ' ']).next().unwrap())
            .collect::<std::collections::BTreeSet<_>>();

        for family in families {
            assert!(text.contains(&format!("# HELP {family} ")), "{family}");
            assert!(text.contains(&format!("# TYPE {family} gauge")), "{family}");
        }
    }

    #[test]
    fn escapes_label_values() {
        assert_eq!(escape("a\\b\"c\nd"), r#"a\\b\"c\nd"#);
    }

    #[test]
    fn writes_atomically_without_leaving_temp_files() {
        let dir = std::env::temp_dir().join(format!("vm-doctor-metrics-{}", std::process::id()));
        let path = dir.join("vm_doctor.prom");

        write_textfile(&path, "first\n").unwrap();
        write_textfile(&path, "second\n").unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), "second\n");
        let entries = fs::read_dir(&dir).unwrap().count();
        assert_eq!(entries, 1, "temporary file left behind");

        fs::remove_dir_all(dir).unwrap();
    }
}
