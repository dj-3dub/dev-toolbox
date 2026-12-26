use super::{AnalysisContext, Analyzer};
use crate::models::{Finding, Severity};

pub struct PackageAnalyzer;

impl Analyzer for PackageAnalyzer {
    fn name(&self) -> &'static str {
        "packages"
    }

    fn analyze(&self, context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
        analyze_updates(context, findings);
        analyze_autoremove(context, findings);
        analyze_package_cache(context, findings);
    }
}

fn analyze_updates(context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
    let Some(result) = context.checks.get("package_updates") else {
        return;
    };

    if result.rc != 0 {
        findings.push(Finding {
            category: "packages".to_string(),
            name: "updates".to_string(),
            severity: Severity::Warn,
            summary: "Package update information could not be collected".to_string(),
            recommendation: Some("Refresh package metadata and rerun VM Doctor.".to_string()),
        });

        return;
    }

    let update_count = result
        .stdout
        .lines()
        .filter(|line| {
            let line = line.trim();

            !line.is_empty() && !line.starts_with("Listing") && !line.starts_with("WARNING")
        })
        .count();

    let severity = match update_count {
        0 => Severity::Pass,
        1..=10 => Severity::Info,
        11..=25 => Severity::Warn,
        _ => Severity::Fail,
    };

    let recommendation = match update_count {
        0 => None,
        1..=10 => Some(
            "Review available updates and install them during the next maintenance window."
                .to_string(),
        ),
        _ => Some(
            "Schedule package maintenance soon; review updates before applying them.".to_string(),
        ),
    };

    findings.push(Finding {
        category: "packages".to_string(),
        name: "updates".to_string(),
        severity,
        summary: format!("{update_count} package updates are available"),
        recommendation,
    });
}

fn analyze_autoremove(context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
    let Some(result) = context.checks.get("pkg_autoremove_dry") else {
        return;
    };

    if result.rc != 0 {
        findings.push(Finding {
            category: "packages".to_string(),
            name: "autoremove".to_string(),
            severity: Severity::Warn,
            summary: "Package autoremove status could not be determined".to_string(),
            recommendation: Some(
                "Run the package manager's autoremove simulation manually.".to_string(),
            ),
        });

        return;
    }

    let count = count_removable(&result.stdout);

    if count == 0 {
        findings.push(Finding {
            category: "packages".to_string(),
            name: "autoremove".to_string(),
            severity: Severity::Pass,
            summary: "No unused packages are pending removal".to_string(),
            recommendation: None,
        });
    } else {
        findings.push(Finding {
            category: "packages".to_string(),
            name: "autoremove".to_string(),
            severity: Severity::Info,
            summary: format!("{count} unused packages can be removed"),
            recommendation: Some(
                "Review with `apt-get -s autoremove` or `dnf repoquery --unneeded` before removing packages."
                    .to_string(),
            ),
        });
    }
}

/// Count removable packages from apt's "N to remove" summary line or, without
/// one, from dnf's list of one package per line.
fn count_removable(output: &str) -> usize {
    let apt_count = output.lines().find_map(|line| {
        let (before, _) = line.split_once(" to remove")?;
        before.split_whitespace().last()?.parse().ok()
    });

    apt_count.unwrap_or_else(|| {
        output
            .lines()
            .filter(|line| !line.trim().is_empty())
            .count()
    })
}

fn analyze_package_cache(context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
    let Some(result) = context.checks.get("pkg_cache") else {
        return;
    };

    if result.rc != 0 {
        return;
    }

    let Some(size_bytes) = parse_du_size(result.stdout.trim()) else {
        return;
    };

    let severity = if size_bytes >= 5 * 1024_u64.pow(3) {
        Severity::Warn
    } else if size_bytes >= 1024_u64.pow(3) {
        Severity::Info
    } else {
        Severity::Pass
    };

    let recommendation = if size_bytes >= 1024_u64.pow(3) {
        Some(
            "Review cached packages and reclaim space with `sudo apt clean` if appropriate."
                .to_string(),
        )
    } else {
        None
    };

    findings.push(Finding {
        category: "packages".to_string(),
        name: "cache".to_string(),
        severity,
        summary: format!("Package cache usage is {}", format_bytes(size_bytes)),
        recommendation,
    });
}

fn parse_du_size(value: &str) -> Option<u64> {
    let token = value.split_whitespace().next()?.trim();

    if token.is_empty() {
        return None;
    }

    let split_at = token
        .find(|character: char| !character.is_ascii_digit() && character != '.')
        .unwrap_or(token.len());

    let number = token[..split_at].parse::<f64>().ok()?;
    let unit = token[split_at..].trim().to_ascii_uppercase();

    let multiplier = match unit.as_str() {
        "" | "B" => 1_f64,
        "K" | "KB" | "KIB" => 1024_f64,
        "M" | "MB" | "MIB" => 1024_f64.powi(2),
        "G" | "GB" | "GIB" => 1024_f64.powi(3),
        "T" | "TB" | "TIB" => 1024_f64.powi(4),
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
    use super::{count_removable, format_bytes, parse_du_size};

    #[test]
    fn counts_removable_packages() {
        for count in [0, 5, 10, 120] {
            let apt = format!(
                "The following packages will be REMOVED:\n  foo*\n\
                 0 upgraded, 0 newly installed, {count} to remove and 3 not upgraded.\n\
                 Purg foo [1.0]"
            );
            assert_eq!(count_removable(&apt), count);
        }

        assert_eq!(count_removable(""), 0);
        assert_eq!(count_removable("foo-0:1.0-1.x86_64\nbar-0:2.0-1.noarch"), 2);
    }

    #[test]
    fn parses_du_sizes() {
        assert_eq!(parse_du_size("8.0K\t/var/cache/apt/archives"), Some(8192));
        assert_eq!(parse_du_size("1.5G /var/cache/apt"), Some(1_610_612_736));
    }

    #[test]
    fn formats_binary_sizes() {
        assert_eq!(format_bytes(8192), "8.00 KiB");
        assert_eq!(format_bytes(1024_u64.pow(3)), "1.00 GiB");
    }
}
