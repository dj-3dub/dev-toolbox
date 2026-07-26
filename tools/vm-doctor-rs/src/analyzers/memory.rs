use super::{AnalysisContext, Analyzer};
use crate::models::{Finding, Severity};

pub struct MemoryAnalyzer;

impl Analyzer for MemoryAnalyzer {
    fn name(&self) -> &'static str {
        "memory"
    }

    fn analyze(&self, context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
        let Some(result) = context.checks.get("free") else {
            return;
        };

        if result.rc != 0 {
            findings.push(Finding {
                category: self.name().to_string(),
                name: "availability".to_string(),
                severity: Severity::Warn,
                summary: "Unable to collect memory usage information".to_string(),
                recommendation: Some("Run `free -h` manually and review memory usage.".to_string()),
            });

            return;
        }

        let Some(memory) = parse_free_output(&result.stdout) else {
            findings.push(Finding {
                category: self.name().to_string(),
                name: "availability".to_string(),
                severity: Severity::Warn,
                summary: "Unable to parse memory usage information".to_string(),
                recommendation: Some(
                    "Run `free -h` manually and verify the output format.".to_string(),
                ),
            });

            return;
        };

        analyze_available_memory(&memory, findings);
        analyze_swap(&memory, findings);
    }
}

#[derive(Debug)]
struct MemoryStats {
    memory_total: u64,
    memory_available: u64,
    swap_total: u64,
    swap_used: u64,
}

fn analyze_available_memory(memory: &MemoryStats, findings: &mut Vec<Finding>) {
    if memory.memory_total == 0 {
        return;
    }

    let available_percent = memory.memory_available.saturating_mul(100) / memory.memory_total;

    let severity = if available_percent < 5 {
        Severity::Fail
    } else if available_percent < 15 {
        Severity::Warn
    } else {
        Severity::Pass
    };

    let recommendation = match severity {
        Severity::Fail => Some(
            "Memory is critically constrained. Identify high-memory processes with \
             `ps aux --sort=-%mem | head` and consider stopping or resizing workloads."
                .to_string(),
        ),
        Severity::Warn => Some(
            "Review high-memory processes with `ps aux --sort=-%mem | head` and confirm \
             the VM has sufficient RAM for its workload."
                .to_string(),
        ),
        _ => None,
    };

    findings.push(Finding {
        category: "memory".to_string(),
        name: "available".to_string(),
        severity,
        summary: format!(
            "{} available memory remains ({available_percent}%)",
            format_bytes(memory.memory_available)
        ),
        recommendation,
    });
}

fn analyze_swap(memory: &MemoryStats, findings: &mut Vec<Finding>) {
    if memory.swap_total == 0 {
        findings.push(Finding {
            category: "memory".to_string(),
            name: "swap".to_string(),
            severity: Severity::Info,
            summary: "No swap space is configured".to_string(),
            recommendation: Some(
                "For small or memory-constrained VMs, consider whether a modest swap file \
                 would provide additional protection against out-of-memory events."
                    .to_string(),
            ),
        });

        return;
    }

    let swap_percent = memory.swap_used.saturating_mul(100) / memory.swap_total;

    let severity = if swap_percent >= 75 {
        Severity::Fail
    } else if swap_percent >= 25 {
        Severity::Warn
    } else if swap_percent > 0 {
        Severity::Info
    } else {
        Severity::Pass
    };

    let recommendation = match severity {
        Severity::Fail => Some(
            "Swap usage is very high. Review memory-intensive processes and sustained \
             memory pressure with `vmstat 1 10`."
                .to_string(),
        ),
        Severity::Warn => Some(
            "Swap usage is elevated. Check whether memory pressure is ongoing with \
             `vmstat 1 10` and inspect high-memory processes."
                .to_string(),
        ),
        Severity::Info => Some(
            "A small amount of swap is in use. This is usually normal unless swap-in and \
             swap-out activity remains high."
                .to_string(),
        ),
        Severity::Pass => None,
    };

    findings.push(Finding {
        category: "memory".to_string(),
        name: "swap".to_string(),
        severity,
        summary: format!(
            "{} of {} swap is in use ({swap_percent}%)",
            format_bytes(memory.swap_used),
            format_bytes(memory.swap_total)
        ),
        recommendation,
    });
}

fn parse_free_output(output: &str) -> Option<MemoryStats> {
    let mut memory_total = None;
    let mut memory_available = None;
    let mut swap_total = None;
    let mut swap_used = None;

    for line in output.lines() {
        let columns: Vec<&str> = line.split_whitespace().collect();

        if columns.first() == Some(&"Mem:") && columns.len() >= 7 {
            memory_total = parse_size(columns[1]);
            memory_available = parse_size(columns[6]);
        }

        if columns.first() == Some(&"Swap:") && columns.len() >= 4 {
            swap_total = parse_size(columns[1]);
            swap_used = parse_size(columns[2]);
        }
    }

    Some(MemoryStats {
        memory_total: memory_total?,
        memory_available: memory_available?,
        swap_total: swap_total.unwrap_or(0),
        swap_used: swap_used.unwrap_or(0),
    })
}

fn parse_size(value: &str) -> Option<u64> {
    let value = value.trim();

    if value.is_empty() {
        return None;
    }

    let split_at = value
        .find(|character: char| !character.is_ascii_digit() && character != '.')
        .unwrap_or(value.len());

    let number = value[..split_at].parse::<f64>().ok()?;
    let unit = value[split_at..].trim().to_ascii_lowercase();

    let multiplier = match unit.as_str() {
        "" | "b" => 1_f64,
        "k" | "kb" | "ki" | "kib" => 1024_f64,
        "m" | "mb" | "mi" | "mib" => 1024_f64.powi(2),
        "g" | "gb" | "gi" | "gib" => 1024_f64.powi(3),
        "t" | "tb" | "ti" | "tib" => 1024_f64.powi(4),
        _ => return None,
    };

    Some((number * multiplier) as u64)
}

fn format_bytes(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = KIB * 1024;
    const GIB: u64 = MIB * 1024;

    if bytes >= GIB {
        format!("{:.2} GiB", bytes as f64 / GIB as f64)
    } else if bytes >= MIB {
        format!("{:.2} MiB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{:.2} KiB", bytes as f64 / KIB as f64)
    } else {
        format!("{bytes} B")
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_free_output, parse_size};

    #[test]
    fn parses_human_readable_sizes() {
        assert_eq!(parse_size("3.8Gi"), Some(4_080_218_931));
        assert_eq!(parse_size("659Mi"), Some(691_011_584));
        assert_eq!(parse_size("0B"), Some(0));
    }

    #[test]
    fn parses_free_output() {
        let output = "\
               total        used        free      shared  buff/cache   available
Mem:           3.8Gi       659Mi       989Mi       1.0Mi       2.5Gi       3.2Gi
Swap:          4.0Gi       268Ki       4.0Gi
";

        let stats = parse_free_output(output).expect("memory stats should parse");

        assert!(stats.memory_total > 0);
        assert!(stats.memory_available > 0);
        assert!(stats.swap_total > 0);
        assert!(stats.swap_used > 0);
    }
}
