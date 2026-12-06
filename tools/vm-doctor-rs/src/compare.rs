use crate::{
    models::{DoctorReport, Finding, Severity},
    report::safe_target,
};
use anyhow::{Context, Result, bail};
use std::{collections::BTreeMap, fs, path::Path};

pub fn compare_latest_reports(report_dir: &Path, host: Option<&str>) -> Result<()> {
    let names = fs::read_dir(report_dir)
        .with_context(|| format!("Unable to read report directory {}", report_dir.display()))?
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect::<Vec<_>>();

    let wanted_target = host.map(safe_target);
    let Some((target, selected)) = select_reports(&names, wanted_target.as_deref()) else {
        match wanted_target {
            Some(target) => bail!(
                "At least two JSON reports for target '{target}' are required in {}",
                report_dir.display()
            ),
            None => bail!(
                "At least two JSON reports for the same target are required in {}",
                report_dir.display()
            ),
        }
    };

    let current_path = report_dir.join(&selected[0]);
    let previous_path = report_dir.join(&selected[1]);

    let previous = read_report(&previous_path)?;
    let current = read_report(&current_path)?;

    println!("VM Doctor Report Comparison");
    println!("===========================");
    println!();
    println!("Target:   {target}");
    println!("Previous: {}", previous_path.display());
    println!("Current:  {}", current_path.display());
    println!();

    print_score_change(&previous, &current);
    print_metric_changes(&previous, &current);
    print_finding_changes(&previous, &current);

    Ok(())
}

/// Split `vm_doctor_<target>_<YYYYmmdd>_<HHMMSS>.json` into target and
/// timestamp. The target may itself contain underscores, so the fixed-width
/// timestamp is taken from the end.
fn parse_report_name(name: &str) -> Option<(&str, &str)> {
    let stem = name.strip_prefix("vm_doctor_")?.strip_suffix(".json")?;

    const TIMESTAMP_LEN: usize = "YYYYmmdd_HHMMSS".len();
    let split_at = stem.len().checked_sub(TIMESTAMP_LEN + 1)?;
    let (target, rest) = stem.split_at(split_at);
    let timestamp = rest.strip_prefix('_')?;

    let valid = timestamp.len() == TIMESTAMP_LEN
        && timestamp
            .char_indices()
            .all(|(i, c)| if i == 8 { c == '_' } else { c.is_ascii_digit() });

    (valid && !target.is_empty()).then_some((target, timestamp))
}

/// Pick the newest two reports (newest first) for one target. With no
/// target given, use the target of the newest report overall, so reports
/// from different hosts are never compared against each other.
fn select_reports(names: &[String], target: Option<&str>) -> Option<(String, [String; 2])> {
    let mut parsed = names
        .iter()
        .filter_map(|name| parse_report_name(name).map(|(t, ts)| (t, ts, name)))
        .collect::<Vec<_>>();

    parsed.sort_by(|left, right| right.1.cmp(left.1));

    let target = match target {
        Some(target) => target,
        None => parsed.first()?.0,
    };

    let mut matching = parsed.iter().filter(|(t, _, _)| *t == target);
    let current = matching.next()?.2.clone();
    let previous = matching.next()?.2.clone();

    Some((target.to_string(), [current, previous]))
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

fn print_metric_changes(previous: &DoctorReport, current: &DoctorReport) {
    println!("Metrics");
    println!("-------");

    print_percent_metric(
        "Root filesystem",
        finding_summary(previous, "filesystem/root").and_then(parse_percent),
        finding_summary(current, "filesystem/root").and_then(parse_percent),
    );

    print_size_metric(
        "Journal usage",
        finding_summary(previous, "journal/disk_usage").and_then(parse_first_size),
        finding_summary(current, "journal/disk_usage").and_then(parse_first_size),
    );

    print_size_metric(
        "Docker cache",
        finding_summary(previous, "cleanup/build_cache").and_then(parse_first_size),
        finding_summary(current, "cleanup/build_cache").and_then(parse_first_size),
    );

    print_size_metric(
        "Available memory",
        finding_summary(previous, "memory/available").and_then(parse_first_size),
        finding_summary(current, "memory/available").and_then(parse_first_size),
    );

    print_load_metrics(
        finding_summary(previous, "performance/load_average"),
        finding_summary(current, "performance/load_average"),
    );

    println!();
}

fn finding_summary<'a>(report: &'a DoctorReport, key: &str) -> Option<&'a str> {
    report
        .health
        .findings
        .iter()
        .find(|finding| format!("{}/{}", finding.category, finding.name) == key)
        .map(|finding| finding.summary.as_str())
}

fn print_percent_metric(label: &str, previous: Option<u64>, current: Option<u64>) {
    match (previous, current) {
        (Some(previous), Some(current)) => {
            let delta = current as i64 - previous as i64;

            println!(
                "{label:<20} {previous}% -> {current}% ({})",
                signed_percent(delta)
            );
        }
        _ => println!("{label:<20} unavailable"),
    }
}

fn print_size_metric(label: &str, previous: Option<u64>, current: Option<u64>) {
    match (previous, current) {
        (Some(previous), Some(current)) => {
            let delta = current as i128 - previous as i128;

            println!(
                "{label:<20} {} -> {} ({})",
                format_bytes(previous),
                format_bytes(current),
                format_signed_bytes(delta)
            );
        }
        _ => println!("{label:<20} unavailable"),
    }
}

fn print_load_metrics(previous: Option<&str>, current: Option<&str>) {
    let previous = previous.and_then(parse_load_averages);
    let current = current.and_then(parse_load_averages);

    match (previous, current) {
        (Some(previous), Some(current)) => {
            println!(
                "{:<20} {:.2} -> {:.2} ({:+.2})",
                "Load 1m",
                previous.0,
                current.0,
                current.0 - previous.0
            );

            println!(
                "{:<20} {:.2} -> {:.2} ({:+.2})",
                "Load 5m",
                previous.1,
                current.1,
                current.1 - previous.1
            );

            println!(
                "{:<20} {:.2} -> {:.2} ({:+.2})",
                "Load 15m",
                previous.2,
                current.2,
                current.2 - previous.2
            );
        }
        _ => println!("{:<20} unavailable", "Load average"),
    }
}

fn parse_percent(summary: &str) -> Option<u64> {
    summary
        .split_whitespace()
        .find_map(|value| value.strip_suffix('%')?.parse::<u64>().ok())
}

fn parse_first_size(summary: &str) -> Option<u64> {
    let tokens: Vec<&str> = summary.split_whitespace().collect();

    for pair in tokens.windows(2) {
        let Ok(number) = pair[0].parse::<f64>() else {
            continue;
        };

        let Some(multiplier) = size_multiplier(pair[1]) else {
            continue;
        };

        return Some((number * multiplier) as u64);
    }

    tokens.iter().find_map(|token| parse_compact_size(token))
}

fn parse_compact_size(value: &str) -> Option<u64> {
    let value = value.trim_matches(|character: char| {
        character == ','
            || character == ';'
            || character == ':'
            || character == '('
            || character == ')'
    });

    let split_at = value
        .find(|character: char| !character.is_ascii_digit() && character != '.')
        .unwrap_or(value.len());

    if split_at == 0 || split_at == value.len() {
        return None;
    }

    let number = value[..split_at].parse::<f64>().ok()?;
    let multiplier = size_multiplier(&value[split_at..])?;

    Some((number * multiplier) as u64)
}

fn size_multiplier(unit: &str) -> Option<f64> {
    let normalized = unit
        .trim_matches(|character: char| {
            character == ','
                || character == ';'
                || character == ':'
                || character == '('
                || character == ')'
        })
        .to_ascii_lowercase();

    match normalized.as_str() {
        "b" => Some(1.0),
        "k" | "kb" | "ki" | "kib" => Some(1024.0),
        "m" | "mb" | "mi" | "mib" => Some(1024_f64.powi(2)),
        "g" | "gb" | "gi" | "gib" => Some(1024_f64.powi(3)),
        "t" | "tb" | "ti" | "tib" => Some(1024_f64.powi(4)),
        _ => None,
    }
}

fn parse_load_averages(summary: &str) -> Option<(f64, f64, f64)> {
    let start = summary.find("are ")? + 4;
    let end = summary[start..].find(" across")? + start;

    let values = summary[start..end]
        .split(',')
        .map(|value| value.trim().parse::<f64>())
        .collect::<Result<Vec<_>, _>>()
        .ok()?;

    if values.len() != 3 {
        return None;
    }

    Some((values[0], values[1], values[2]))
}

fn format_bytes(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = KIB * 1024;
    const GIB: u64 = MIB * 1024;
    const TIB: u64 = GIB * 1024;

    if bytes >= TIB {
        format!("{:.2} TiB", bytes as f64 / TIB as f64)
    } else if bytes >= GIB {
        format!("{:.2} GiB", bytes as f64 / GIB as f64)
    } else if bytes >= MIB {
        format!("{:.2} MiB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{:.2} KiB", bytes as f64 / KIB as f64)
    } else {
        format!("{bytes} B")
    }
}

fn format_signed_bytes(bytes: i128) -> String {
    if bytes == 0 {
        return "0 B".to_string();
    }

    let sign = if bytes > 0 { "+" } else { "-" };
    let absolute = bytes.unsigned_abs() as u64;

    format!("{sign}{}", format_bytes(absolute))
}

fn signed_percent(value: i64) -> String {
    if value > 0 {
        format!("+{value}%")
    } else {
        format!("{value}%")
    }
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
    use super::{
        parse_compact_size, parse_first_size, parse_load_averages, parse_percent,
        parse_report_name, select_reports, signed_number,
    };

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn parses_report_names_with_underscored_targets() {
        assert_eq!(
            parse_report_name("vm_doctor_tim_192.168.2.51_20261206_101500.json"),
            Some(("tim_192.168.2.51", "20261206_101500"))
        );
        assert_eq!(
            parse_report_name("vm_doctor_localhost_20261206_101500.txt"),
            None
        );
        assert_eq!(parse_report_name("vm_doctor_20261206_101500.json"), None);
        assert_eq!(
            parse_report_name("vm_doctor_host_2026xx06_101500.json"),
            None
        );
    }

    #[test]
    fn never_compares_reports_from_different_hosts() {
        // Sorting by filename would pick both web01 reports as "newest"
        // even though localhost ran most recently.
        let files = names(&[
            "vm_doctor_localhost_20261201_090000.json",
            "vm_doctor_localhost_20261206_090000.json",
            "vm_doctor_web01_20261101_090000.json",
            "vm_doctor_web01_20261102_090000.json",
        ]);

        let (target, [current, previous]) = select_reports(&files, None).unwrap();
        assert_eq!(target, "localhost");
        assert_eq!(current, "vm_doctor_localhost_20261206_090000.json");
        assert_eq!(previous, "vm_doctor_localhost_20261201_090000.json");

        let (target, [current, _]) = select_reports(&files, Some("web01")).unwrap();
        assert_eq!(target, "web01");
        assert_eq!(current, "vm_doctor_web01_20261102_090000.json");
    }

    #[test]
    fn requires_two_reports_for_the_target() {
        let files = names(&[
            "vm_doctor_localhost_20261206_090000.json",
            "vm_doctor_web01_20261101_090000.json",
            "vm_doctor_web01_20261102_090000.json",
        ]);

        assert!(select_reports(&files, None).is_none());
        assert!(select_reports(&files, Some("db01")).is_none());
    }

    #[test]
    fn formats_signed_score_changes() {
        assert_eq!(signed_number(5), "+5");
        assert_eq!(signed_number(0), "0");
        assert_eq!(signed_number(-5), "-5");
    }

    #[test]
    fn parses_percent_metric() {
        assert_eq!(
            parse_percent("/dev/sda1 mounted on / is 40% full"),
            Some(40)
        );
    }

    #[test]
    fn parses_compact_sizes() {
        assert_eq!(
            parse_compact_size("3.61GB"),
            Some((3.61 * 1024_f64.powi(3)) as u64)
        );

        assert_eq!(
            parse_compact_size("482.10MiB"),
            Some((482.10 * 1024_f64.powi(2)) as u64)
        );
    }

    #[test]
    fn parses_spaced_sizes() {
        assert_eq!(
            parse_first_size("Systemd journal usage is 482.10 MiB"),
            Some((482.10 * 1024_f64.powi(2)) as u64)
        );

        assert_eq!(
            parse_first_size("3.61GB of Docker build cache may contain reclaimable data"),
            Some((3.61 * 1024_f64.powi(3)) as u64)
        );
    }

    #[test]
    fn parses_load_summary() {
        assert_eq!(
            parse_load_averages("Load averages are 0.05, 0.22, 0.15 across 4 CPUs"),
            Some((0.05, 0.22, 0.15))
        );
    }
}
