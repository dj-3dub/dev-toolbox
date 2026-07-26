use super::{AnalysisContext, Analyzer};
use crate::models::{Finding, Severity};

pub struct JournalAnalyzer;

impl Analyzer for JournalAnalyzer {
    fn name(&self) -> &'static str {
        "journal"
    }

    fn analyze(&self, context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
        let Some(result) = context.checks.get("journal_usage") else {
            return;
        };

        if result.rc != 0 {
            findings.push(Finding {
                category: self.name().to_string(),
                name: "disk_usage".to_string(),
                severity: Severity::Warn,
                summary: "Unable to determine systemd journal disk usage".to_string(),
                recommendation: Some(
                    "Run `journalctl --disk-usage` manually and review journal retention."
                        .to_string(),
                ),
            });

            return;
        }

        let Some(bytes) = parse_journal_usage(&result.stdout) else {
            findings.push(Finding {
                category: self.name().to_string(),
                name: "disk_usage".to_string(),
                severity: Severity::Warn,
                summary: "Unable to parse systemd journal disk usage".to_string(),
                recommendation: Some(
                    "Run `journalctl --disk-usage` manually and verify the output format."
                        .to_string(),
                ),
            });

            return;
        };

        let one_gib = 1024_u64.pow(3);

        let severity = if bytes >= 5 * one_gib {
            Severity::Fail
        } else if bytes >= 2 * one_gib {
            Severity::Warn
        } else if bytes >= 500 * 1024_u64.pow(2) {
            Severity::Info
        } else {
            Severity::Pass
        };

        let recommendation = match severity {
            Severity::Fail => Some(
                "Journal usage is excessive. Review retention settings and consider \
                 `sudo journalctl --vacuum-size=1G` after confirming older logs are not needed."
                    .to_string(),
            ),
            Severity::Warn => Some(
                "Review journal retention with `journalctl --disk-usage`; consider \
                 `sudo journalctl --vacuum-time=14d` or a size-based limit."
                    .to_string(),
            ),
            Severity::Info => Some(
                "Journal usage is moderate. No immediate action is required, but retention \
                 limits may be worth reviewing on small disks."
                    .to_string(),
            ),
            Severity::Pass => None,
        };

        findings.push(Finding {
            category: self.name().to_string(),
            name: "disk_usage".to_string(),
            severity,
            summary: format!("Systemd journal usage is {}", format_bytes(bytes)),
            recommendation,
        });
    }
}

fn parse_journal_usage(output: &str) -> Option<u64> {
    let marker = "take up";
    let start = output.find(marker)? + marker.len();
    let remainder = output[start..].trim();

    let token = remainder.split_whitespace().next()?;
    parse_size(token)
}

fn parse_size(value: &str) -> Option<u64> {
    let value = value.trim().trim_end_matches('.');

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
    use super::parse_journal_usage;

    #[test]
    fn parses_megabyte_journal_usage() {
        let output = "Archived and active journals take up 473.7M in the file system.";

        assert_eq!(parse_journal_usage(output), Some(496_710_451));
    }

    #[test]
    fn parses_gigabyte_journal_usage() {
        let output = "Archived and active journals take up 2.5G in the file system.";

        assert_eq!(parse_journal_usage(output), Some(2_684_354_560));
    }
}
