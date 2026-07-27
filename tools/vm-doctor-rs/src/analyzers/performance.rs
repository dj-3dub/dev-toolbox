use super::{AnalysisContext, Analyzer};
use crate::models::{Finding, Severity};

pub struct PerformanceAnalyzer;

impl Analyzer for PerformanceAnalyzer {
    fn name(&self) -> &'static str {
        "performance"
    }

    fn analyze(&self, context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
        analyze_load(context, findings);
        analyze_cpu_processes(context, findings);
        analyze_memory_processes(context, findings);
    }
}

#[derive(Debug)]
struct LoadStats {
    cpu_count: f64,
    one_minute: f64,
    five_minutes: f64,
    fifteen_minutes: f64,
}

fn analyze_load(context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
    let Some(stats) = parse_load_stats(context) else {
        findings.push(Finding {
            category: "performance".to_string(),
            name: "load_average".to_string(),
            severity: Severity::Warn,
            summary: "Unable to parse CPU count or system load average".to_string(),
            recommendation: Some("Review `nproc` and `/proc/loadavg` manually.".to_string()),
        });

        return;
    };

    let sustained_ratio = stats.fifteen_minutes / stats.cpu_count;
    let recent_ratio = stats.one_minute / stats.cpu_count;

    let severity = if sustained_ratio >= 2.0 {
        Severity::Fail
    } else if sustained_ratio >= 1.0 {
        Severity::Warn
    } else if sustained_ratio >= 0.70 || recent_ratio >= 1.0 {
        Severity::Info
    } else {
        Severity::Pass
    };

    let recommendation = match severity {
        Severity::Fail => Some(
            "Sustained load is more than twice the available CPU capacity. Review CPU-heavy \
             processes and blocked tasks with `top`, `ps`, and `vmstat 1 10`."
                .to_string(),
        ),
        Severity::Warn => Some(
            "Sustained load is at or above available CPU capacity. Identify busy processes \
             with `ps aux --sort=-%cpu | head` and check for blocked I/O."
                .to_string(),
        ),
        Severity::Info => Some(
            "Load is elevated but not yet critical. Continue monitoring for sustained pressure."
                .to_string(),
        ),
        Severity::Pass => None,
    };

    findings.push(Finding {
        category: "performance".to_string(),
        name: "load_average".to_string(),
        severity,
        summary: format!(
            "Load averages are {:.2}, {:.2}, {:.2} across {} CPUs",
            stats.one_minute, stats.five_minutes, stats.fifteen_minutes, stats.cpu_count as u64
        ),
        recommendation,
    });
}

fn analyze_cpu_processes(context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
    let Some(result) = context.checks.get("top_cpu") else {
        return;
    };

    let processes = parse_processes(&result.stdout);
    let high_cpu: Vec<&ProcessUsage> = processes
        .iter()
        .filter(|process| process.cpu_percent >= 90.0 && !is_measurement_process(&process.command))
        .collect();

    if high_cpu.is_empty() {
        findings.push(Finding {
            category: "performance".to_string(),
            name: "high_cpu_processes".to_string(),
            severity: Severity::Pass,
            summary: "No sustained high-CPU processes detected in the snapshot".to_string(),
            recommendation: None,
        });

        return;
    }

    let names = high_cpu
        .iter()
        .take(5)
        .map(|process| format!("{} ({:.1}%)", process.command, process.cpu_percent))
        .collect::<Vec<_>>()
        .join(", ");

    findings.push(Finding {
        category: "performance".to_string(),
        name: "high_cpu_processes".to_string(),
        severity: Severity::Info,
        summary: format!("High-CPU processes observed: {names}"),
        recommendation: Some(
            "Confirm whether usage is sustained with `top` or `pidstat 1 10`.".to_string(),
        ),
    });
}

fn analyze_memory_processes(context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
    let Some(result) = context.checks.get("top_mem") else {
        return;
    };

    let processes = parse_processes(&result.stdout);
    let high_memory: Vec<&ProcessUsage> = processes
        .iter()
        .filter(|process| {
            process.memory_percent >= 25.0 && !is_measurement_process(&process.command)
        })
        .collect();

    if high_memory.is_empty() {
        findings.push(Finding {
            category: "performance".to_string(),
            name: "high_memory_processes".to_string(),
            severity: Severity::Pass,
            summary: "No single process exceeds 25% memory usage".to_string(),
            recommendation: None,
        });

        return;
    }

    let names = high_memory
        .iter()
        .take(5)
        .map(|process| format!("{} ({:.1}%)", process.command, process.memory_percent))
        .collect::<Vec<_>>()
        .join(", ");

    findings.push(Finding {
        category: "performance".to_string(),
        name: "high_memory_processes".to_string(),
        severity: Severity::Warn,
        summary: format!("High-memory processes observed: {names}"),
        recommendation: Some(
            "Review whether these processes are appropriately sized for the VM.".to_string(),
        ),
    });
}

fn parse_load_stats(context: &AnalysisContext<'_>) -> Option<LoadStats> {
    let cpu_count = context
        .checks
        .get("cpu_count")?
        .stdout
        .trim()
        .parse::<f64>()
        .ok()?;

    if cpu_count <= 0.0 {
        return None;
    }

    let load_columns: Vec<&str> = context
        .checks
        .get("loadavg")?
        .stdout
        .split_whitespace()
        .collect();

    Some(LoadStats {
        cpu_count,
        one_minute: load_columns.first()?.parse().ok()?,
        five_minutes: load_columns.get(1)?.parse().ok()?,
        fifteen_minutes: load_columns.get(2)?.parse().ok()?,
    })
}

#[derive(Debug)]
struct ProcessUsage {
    cpu_percent: f64,
    memory_percent: f64,
    command: String,
}

fn parse_processes(output: &str) -> Vec<ProcessUsage> {
    output
        .lines()
        .skip(1)
        .filter_map(|line| {
            let columns: Vec<&str> = line.split_whitespace().collect();

            if columns.len() < 11 {
                return None;
            }

            Some(ProcessUsage {
                cpu_percent: columns[2].parse().ok()?,
                memory_percent: columns[3].parse().ok()?,
                command: columns[10..].join(" "),
            })
        })
        .collect()
}

fn is_measurement_process(command: &str) -> bool {
    command.contains("ps aux") || command.contains("head -25") || command.contains("vm-doctor")
}

#[cfg(test)]
mod tests {
    use super::{is_measurement_process, parse_processes};

    #[test]
    fn excludes_measurement_commands() {
        assert!(is_measurement_process("ps aux --sort=-%cpu"));
        assert!(is_measurement_process("./vm-doctor --outdir reports"));
        assert!(!is_measurement_process("/usr/bin/dockerd"));
    }

    #[test]
    fn parses_process_snapshot() {
        let output = "\
USER PID %CPU %MEM VSZ RSS TTY STAT START TIME COMMAND
root 100 12.5 3.7 1000 200 ? S 10:00 0:01 /usr/bin/dockerd
";

        let processes = parse_processes(output);

        assert_eq!(processes.len(), 1);
        assert_eq!(processes[0].cpu_percent, 12.5);
        assert_eq!(processes[0].memory_percent, 3.7);
    }
}
