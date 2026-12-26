use crate::{
    analyzers::{
        AnalysisContext, Analyzer, cleanup::CleanupAnalyzer, docker::DockerAnalyzer,
        filesystem::FilesystemAnalyzer, journal::JournalAnalyzer, memory::MemoryAnalyzer,
        package::PackageAnalyzer, performance::PerformanceAnalyzer, service::ServiceAnalyzer,
        storage::StorageAnalyzer,
    },
    models::{CommandResult, DockerHealth, Finding, HealthSummary, Severity},
};

use std::collections::BTreeMap;
use toolbox_core::exec::TIMEOUT_EXIT_CODE;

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
        Box::new(PerformanceAnalyzer),
        Box::new(StorageAnalyzer),
        Box::new(CleanupAnalyzer),
    ];

    for analyzer in analyzers {
        analyzer.analyze(&context, &mut findings);
    }

    report_timeouts(checks, docker, &mut findings);

    build_summary(findings)
}

/// A timed-out check leaves its analyzer without data, which would otherwise
/// drop that analyzer's findings and silently *raise* the score. Report each
/// timeout as a warning so missing data is visible and costs points.
fn report_timeouts(
    checks: &BTreeMap<String, CommandResult>,
    docker: &BTreeMap<String, CommandResult>,
    findings: &mut Vec<Finding>,
) {
    for (name, result) in checks.iter().chain(docker) {
        if result.rc == TIMEOUT_EXIT_CODE {
            findings.push(Finding {
                category: "collection".into(),
                name: name.clone(),
                severity: Severity::Warn,
                summary: format!(
                    "`{name}` timed out; findings that depend on it are missing from this report"
                ),
                recommendation: Some(
                    "Re-run with a larger --timeout, or run the command by hand to see why it is slow."
                        .into(),
                ),
            });
        }
    }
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
    use super::{build_summary, report_timeouts};
    use crate::models::{CommandResult, Finding, Severity};
    use std::collections::BTreeMap;

    fn result(rc: i32) -> CommandResult {
        CommandResult {
            cmd: String::new(),
            rc,
            stdout: String::new(),
            stderr: String::new(),
        }
    }

    #[test]
    fn timed_out_checks_become_warnings() {
        let checks = BTreeMap::from([("df".into(), result(0)), ("du_root".into(), result(124))]);
        let docker = BTreeMap::from([
            ("docker_df".into(), result(124)),
            ("docker_ps".into(), result(1)),
        ]);

        let mut findings = Vec::new();
        report_timeouts(&checks, &docker, &mut findings);

        let names = findings
            .iter()
            .map(|f| (f.category.as_str(), f.name.as_str(), f.severity.clone()))
            .collect::<Vec<_>>();

        assert_eq!(names.len(), 2);
        assert!(
            names
                .iter()
                .all(|(category, _, severity)| *category == "collection"
                    && matches!(severity, Severity::Warn))
        );
        assert!(names.iter().any(|(_, name, _)| *name == "du_root"));
        assert!(names.iter().any(|(_, name, _)| *name == "docker_df"));
    }

    #[test]
    fn inaccessible_docker_is_not_a_pass() {
        let docker = ["docker_ps", "docker_df", "docker_exited"]
            .map(|name| (name.to_string(), result(1)))
            .into();
        let health = crate::docker::docker_health_summary(&docker);
        let summary = super::analyze(&BTreeMap::new(), &docker, true, health.as_ref());

        let docker_findings = summary
            .findings
            .iter()
            .filter(|f| f.category == "docker" || f.name == "build_cache")
            .collect::<Vec<_>>();

        assert_eq!(docker_findings.len(), 1, "{docker_findings:?}");
        assert_eq!(docker_findings[0].name, "availability");
        assert!(matches!(docker_findings[0].severity, Severity::Warn));
    }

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
