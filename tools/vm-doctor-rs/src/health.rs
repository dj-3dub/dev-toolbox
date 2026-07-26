use crate::{
    analyzers::{
        AnalysisContext, Analyzer, cleanup::CleanupAnalyzer, docker::DockerAnalyzer,
        filesystem::FilesystemAnalyzer, journal::JournalAnalyzer, memory::MemoryAnalyzer,
        package::PackageAnalyzer, service::ServiceAnalyzer,
    },
    models::{CommandResult, DockerHealth, Finding, HealthSummary, Severity},
};

use std::collections::BTreeMap;

pub fn analyze(
    checks: &BTreeMap<String, CommandResult>,
    docker: &BTreeMap<String, CommandResult>,
    docker_present: bool,
    docker_health: Option<&DockerHealth>,
) -> HealthSummary {
    let mut findings = Vec::new();

    let context = AnalysisContext {
        checks,
        docker,
        docker_present,
        docker_health,
    };

    let analyzers: Vec<Box<dyn Analyzer>> = vec![
        Box::new(FilesystemAnalyzer),
        Box::new(DockerAnalyzer),
        Box::new(PackageAnalyzer),
        Box::new(ServiceAnalyzer),
        Box::new(MemoryAnalyzer),
        Box::new(JournalAnalyzer),
        Box::new(CleanupAnalyzer),
    ];

    for analyzer in analyzers {
        analyzer.analyze(&context, &mut findings);
    }

    // Temporary until everything becomes plugins
    analyze_large_files(checks, &mut findings);

    build_summary(findings)
}

fn analyze_large_files(checks: &BTreeMap<String, CommandResult>, findings: &mut Vec<Finding>) {
    let Some(result) = checks.get("big_files") else {
        return;
    };

    let Some(line) = result
        .stdout
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
    else {
        findings.push(Finding {
            category: "storage".to_string(),
            name: "large_files".to_string(),
            severity: Severity::Pass,
            summary: "No files larger than 500 MB were discovered".to_string(),
            recommendation: None,
        });

        return;
    };

    let mut parts = line.splitn(2, char::is_whitespace);

    let size_bytes = parts
        .next()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .unwrap_or(0);

    let path = parts.next().unwrap_or("unknown").trim();

    findings.push(Finding {
        category: "storage".to_string(),
        name: "largest_file".to_string(),
        severity: Severity::Info,
        summary: format!(
            "Largest discovered file is {} bytes at {}",
            size_bytes, path
        ),
        recommendation: None,
    });
}

fn build_summary(findings: Vec<Finding>) -> HealthSummary {
    let pass = findings
        .iter()
        .filter(|f| matches!(f.severity, Severity::Pass))
        .count();

    let info = findings
        .iter()
        .filter(|f| matches!(f.severity, Severity::Info))
        .count();

    let warn = findings
        .iter()
        .filter(|f| matches!(f.severity, Severity::Warn))
        .count();

    let fail = findings
        .iter()
        .filter(|f| matches!(f.severity, Severity::Fail))
        .count();

    let deductions = warn * 5 + fail * 15;
    let score = 100usize.saturating_sub(deductions).min(100) as u8;

    HealthSummary {
        score,
        pass,
        info,
        warn,
        fail,
        findings,
    }
}

#[cfg(test)]
mod tests {
    use super::build_summary;
    use crate::models::{Finding, Severity};

    #[test]
    fn health_score_deducts_for_warnings_and_failures() {
        let summary = build_summary(vec![
            Finding {
                category: "test".into(),
                name: "pass".into(),
                severity: Severity::Pass,
                summary: String::new(),
                recommendation: None,
            },
            Finding {
                category: "test".into(),
                name: "info".into(),
                severity: Severity::Info,
                summary: String::new(),
                recommendation: None,
            },
            Finding {
                category: "test".into(),
                name: "warn".into(),
                severity: Severity::Warn,
                summary: String::new(),
                recommendation: None,
            },
            Finding {
                category: "test".into(),
                name: "fail".into(),
                severity: Severity::Fail,
                summary: String::new(),
                recommendation: None,
            },
        ]);

        assert_eq!(summary.score, 80);
        assert_eq!(summary.pass, 1);
        assert_eq!(summary.info, 1);
        assert_eq!(summary.warn, 1);
        assert_eq!(summary.fail, 1);
    }

    #[test]
    fn health_score_does_not_underflow() {
        let findings = (0..10)
            .map(|i| Finding {
                category: "test".into(),
                name: format!("failure-{i}"),
                severity: Severity::Fail,
                summary: String::new(),
                recommendation: None,
            })
            .collect();

        let summary = build_summary(findings);

        assert_eq!(summary.score, 0);
    }
}
