use super::{AnalysisContext, Analyzer};
use crate::models::{Finding, Severity};

pub struct StorageAnalyzer;

impl Analyzer for StorageAnalyzer {
    fn name(&self) -> &'static str {
        "storage"
    }

    fn analyze(&self, context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
        let Some(result) = context.checks.get("big_files") else {
            return;
        };

        if result.rc != 0 {
            findings.push(Finding {
                category: self.name().to_string(),
                name: "large_files".to_string(),
                severity: Severity::Warn,
                summary: "Unable to inspect large files".to_string(),
                recommendation: Some(
                    "Run a privileged large-file search manually and review disk usage."
                        .to_string(),
                ),
            });

            return;
        }

        let files = parse_large_files(&result.stdout);

        if files.is_empty() {
            findings.push(Finding {
                category: self.name().to_string(),
                name: "large_files".to_string(),
                severity: Severity::Pass,
                summary: "No files larger than 500 MiB were discovered".to_string(),
                recommendation: None,
            });

            return;
        }

        let actionable: Vec<&LargeFile> = files
            .iter()
            .filter(|file| !is_expected_system_file(&file.path))
            .collect();

        let largest = files
            .iter()
            .max_by_key(|file| file.size_bytes)
            .expect("files is not empty");

        if actionable.is_empty() {
            findings.push(Finding {
                category: self.name().to_string(),
                name: "large_files".to_string(),
                severity: Severity::Info,
                summary: format!(
                    "Largest file is {} at {}; all discovered large files appear system-managed",
                    format_bytes(largest.size_bytes),
                    largest.path
                ),
                recommendation: None,
            });

            return;
        }

        let actionable_bytes: u64 = actionable.iter().map(|file| file.size_bytes).sum();

        let severity = if actionable_bytes >= 20 * 1024_u64.pow(3) {
            Severity::Warn
        } else {
            Severity::Info
        };

        let examples = actionable
            .iter()
            .rev()
            .take(3)
            .map(|file| format!("{} ({})", file.path, format_bytes(file.size_bytes)))
            .collect::<Vec<_>>()
            .join(", ");

        findings.push(Finding {
            category: self.name().to_string(),
            name: "large_files".to_string(),
            severity,
            summary: format!(
                "{} potentially reviewable large files total {}: {}",
                actionable.len(),
                format_bytes(actionable_bytes),
                examples
            ),
            recommendation: Some(
                "Confirm ownership and purpose before deleting files. Use `du`, `lsof`, and application-specific cleanup procedures."
                    .to_string(),
            ),
        });
    }
}

#[derive(Debug)]
struct LargeFile {
    size_bytes: u64,
    path: String,
}

fn parse_large_files(output: &str) -> Vec<LargeFile> {
    output
        .lines()
        .filter_map(|line| {
            let mut parts = line.trim().splitn(2, char::is_whitespace);

            let size_bytes = parts.next()?.parse::<u64>().ok()?;
            let path = parts.next()?.trim();

            if path.is_empty() {
                return None;
            }

            Some(LargeFile {
                size_bytes,
                path: path.to_string(),
            })
        })
        .collect()
}

fn is_expected_system_file(path: &str) -> bool {
    path == "/swap.img"
        || path.starts_with("/var/lib/containerd/")
        || path.starts_with("/var/lib/docker/")
        || path.starts_with("/proc/")
        || path.starts_with("/sys/")
}

fn format_bytes(bytes: u64) -> String {
    const MIB: u64 = 1024 * 1024;
    const GIB: u64 = MIB * 1024;
    const TIB: u64 = GIB * 1024;

    if bytes >= TIB {
        format!("{:.2} TiB", bytes as f64 / TIB as f64)
    } else if bytes >= GIB {
        format!("{:.2} GiB", bytes as f64 / GIB as f64)
    } else {
        format!("{:.2} MiB", bytes as f64 / MIB as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::{is_expected_system_file, parse_large_files};

    #[test]
    fn parses_large_files() {
        let output = "\
631025470  /var/lib/containerd/blob
4098883584  /swap.img
";

        let files = parse_large_files(output);

        assert_eq!(files.len(), 2);
        assert_eq!(files[1].size_bytes, 4_098_883_584);
        assert_eq!(files[1].path, "/swap.img");
    }

    #[test]
    fn recognizes_system_managed_files() {
        assert!(is_expected_system_file("/swap.img"));
        assert!(is_expected_system_file("/var/lib/containerd/blob"));
        assert!(is_expected_system_file("/var/lib/docker/overlay2/file"));
        assert!(!is_expected_system_file("/home/tim/archive.iso"));
    }
}
