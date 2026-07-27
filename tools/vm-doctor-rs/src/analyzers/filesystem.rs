use super::{AnalysisContext, Analyzer};
use crate::models::{Finding, Severity};

pub struct FilesystemAnalyzer;

impl Analyzer for FilesystemAnalyzer {
    fn name(&self) -> &'static str {
        "filesystem"
    }

    fn analyze(&self, context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
        let Some(df) = context.checks.get("df") else {
            findings.push(Finding {
                category: "filesystem".to_string(),
                name: "disk_usage".to_string(),
                severity: Severity::Warn,
                summary: "Disk-usage information was unavailable".to_string(),
                recommendation: Some(
                    "Verify that `df` is available and rerun the audit.".to_string(),
                ),
            });
            return;
        };

        let mut discovered = 0;

        for line in df.stdout.lines().skip(1) {
            let parts: Vec<&str> = line.split_whitespace().collect();

            if parts.len() < 7 {
                continue;
            }

            let filesystem = parts[0];
            let filesystem_type = parts[1];
            let usage = parts[5];
            let mountpoint = parts[6];

            if matches!(
                filesystem_type,
                "tmpfs" | "devtmpfs" | "squashfs" | "overlay"
            ) {
                continue;
            }

            let Some(percent) = usage
                .strip_suffix('%')
                .and_then(|value| value.parse::<u8>().ok())
            else {
                continue;
            };

            discovered += 1;

            let (severity, recommendation) = if percent >= 90 {
                (
                    Severity::Fail,
                    Some(format!(
                        "Inspect large files and directories on {mountpoint}; usage is critically high."
                    )),
                )
            } else if percent >= 80 {
                (
                    Severity::Warn,
                    Some(format!(
                        "Review storage growth on {mountpoint} before it reaches critical capacity."
                    )),
                )
            } else {
                (Severity::Pass, None)
            };

            findings.push(Finding {
                category: self.name().to_string(),
                name: mount_name(mountpoint),
                severity,
                summary: format!("{filesystem} mounted on {mountpoint} is {percent}% full"),
                recommendation,
            });
        }

        if discovered == 0 {
            findings.push(Finding {
                category: self.name().to_string(),
                name: "disk_usage".to_string(),
                severity: Severity::Warn,
                summary: "No filesystem usage records could be parsed".to_string(),
                recommendation: Some(
                    "Review the captured `df -hT` output for an unexpected format.".to_string(),
                ),
            });
        }
    }
}

fn mount_name(mountpoint: &str) -> String {
    match mountpoint {
        "/" => "root".to_string(),
        path => path.trim_start_matches('/').replace('/', "_"),
    }
}

#[cfg(test)]
mod tests {
    use super::mount_name;

    #[test]
    fn formats_mount_names() {
        assert_eq!(mount_name("/"), "root");
        assert_eq!(mount_name("/boot"), "boot");
        assert_eq!(
            mount_name("/sys/firmware/efi/efivars"),
            "sys_firmware_efi_efivars"
        );
    }
}
