use super::{AnalysisContext, Analyzer};
use crate::models::{Finding, Severity};

pub struct ServiceAnalyzer;

impl Analyzer for ServiceAnalyzer {
    fn name(&self) -> &'static str {
        "services"
    }

    fn analyze(&self, context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
        let Some(result) = context.checks.get("failed_services") else {
            return;
        };

        if result.rc != 0 {
            findings.push(Finding {
                category: self.name().to_string(),
                name: "failed_units".to_string(),
                severity: Severity::Warn,
                summary: "Unable to determine failed systemd services".to_string(),
                recommendation: Some(
                    "Run `systemctl --failed` manually and review any failed units.".to_string(),
                ),
            });

            return;
        }

        let failed_units = parse_failed_units(&result.stdout);

        if failed_units.is_empty() {
            findings.push(Finding {
                category: self.name().to_string(),
                name: "failed_units".to_string(),
                severity: Severity::Pass,
                summary: "No failed systemd services detected".to_string(),
                recommendation: None,
            });

            return;
        }

        let severity = if failed_units.len() >= 5 {
            Severity::Fail
        } else {
            Severity::Warn
        };

        findings.push(Finding {
            category: self.name().to_string(),
            name: "failed_units".to_string(),
            severity,
            summary: format!(
                "{} failed systemd services detected: {}",
                failed_units.len(),
                failed_units.join(", ")
            ),
            recommendation: Some(
                "Inspect each unit with `systemctl status <unit>` and \
                 `journalctl -u <unit> --since today`."
                    .to_string(),
            ),
        });
    }
}

fn parse_failed_units(output: &str) -> Vec<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter(|line| {
            !line.starts_with("UNIT ")
                && !line.starts_with("LOAD ")
                && !line.starts_with("Legend:")
                && !line.starts_with("ACTIVE ")
                && !line.starts_with("SUB ")
                && !line.contains("loaded units listed")
        })
        .filter_map(|line| {
            let normalized = line.trim_start_matches('●').trim();
            let unit = normalized.split_whitespace().next()?;

            if unit.ends_with(".service")
                || unit.ends_with(".socket")
                || unit.ends_with(".mount")
                || unit.ends_with(".timer")
                || unit.ends_with(".target")
            {
                Some(unit.to_string())
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::parse_failed_units;

    #[test]
    fn returns_no_units_for_clean_output() {
        let output = "\
UNIT LOAD ACTIVE SUB DESCRIPTION

0 loaded units listed.
";

        assert!(parse_failed_units(output).is_empty());
    }

    #[test]
    fn extracts_failed_units() {
        let output = "\
  UNIT               LOAD   ACTIVE SUB    DESCRIPTION
● nginx.service      loaded failed failed Web server
● backup.timer       loaded failed failed Backup timer

2 loaded units listed.
";

        assert_eq!(
            parse_failed_units(output),
            vec!["nginx.service", "backup.timer"]
        );
    }
}
