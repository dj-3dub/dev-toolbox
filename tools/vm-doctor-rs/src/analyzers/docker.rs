use super::{AnalysisContext, Analyzer};
use crate::models::{Finding, Severity};

pub struct DockerAnalyzer;

impl Analyzer for DockerAnalyzer {
    fn name(&self) -> &'static str {
        "docker"
    }

    fn analyze(&self, context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
        if !context.docker_present {
            findings.push(Finding {
                category: self.name().to_string(),
                name: "availability".to_string(),
                severity: Severity::Warn,
                summary: "Docker is not installed or unavailable".to_string(),
                recommendation: None,
            });

            return;
        }

        if context.docker.get("docker_ps").is_some_and(|ps| ps.rc != 0) {
            findings.push(Finding {
                category: self.name().to_string(),
                name: "availability".to_string(),
                severity: Severity::Warn,
                summary: "Docker is installed but could not be queried".to_string(),
                recommendation: Some(
                    "Check that the daemon is running and that this user can access the Docker socket."
                        .to_string(),
                ),
            });

            return;
        }

        findings.push(Finding {
            category: self.name().to_string(),
            name: "availability".to_string(),
            severity: Severity::Pass,
            summary: "Docker is available".to_string(),
            recommendation: None,
        });

        let Some(health) = context.docker_health else {
            findings.push(Finding {
                category: self.name().to_string(),
                name: "health_data".to_string(),
                severity: Severity::Warn,
                summary: "Docker health details were unavailable".to_string(),
                recommendation: Some(
                    "Verify access to the Docker socket and rerun the audit.".to_string(),
                ),
            });

            return;
        };

        let cache_severity = if health.build_cache_bytes >= 10 * 1024_u64.pow(3) {
            Severity::Fail
        } else if health.build_cache_bytes >= 5 * 1024_u64.pow(3) {
            Severity::Warn
        } else {
            Severity::Pass
        };

        findings.push(Finding {
            category: self.name().to_string(),
            name: "build_cache".to_string(),
            severity: cache_severity,
            summary: format!(
                "Docker build cache usage is {}",
                health.build_cache_human
            ),
            recommendation: if health.build_cache_bytes >= 5 * 1024_u64.pow(3) {
                Some(
                    "Review cache with `docker builder du` and remove unused cache with `docker builder prune`."
                        .to_string(),
                )
            } else {
                None
            },
        });

        let exited_severity = if health.exited_containers >= 10 {
            Severity::Fail
        } else if health.exited_containers >= 3 {
            Severity::Warn
        } else {
            Severity::Pass
        };

        findings.push(Finding {
            category: self.name().to_string(),
            name: "exited_containers".to_string(),
            severity: exited_severity,
            summary: format!(
                "{} exited Docker containers detected",
                health.exited_containers
            ),
            recommendation: if health.exited_containers >= 3 {
                Some(
                    "Review exited containers and remove unused ones with `docker container prune`."
                        .to_string(),
                )
            } else {
                None
            },
        });

        let image_severity = if health.large_images.len() >= 6 {
            Severity::Fail
        } else if health.large_images.len() >= 3 {
            Severity::Warn
        } else {
            Severity::Pass
        };

        findings.push(Finding {
            category: self.name().to_string(),
            name: "large_images".to_string(),
            severity: image_severity,
            summary: format!(
                "{} Docker images are at least 1 GB",
                health.large_images.len()
            ),
            recommendation: if health.large_images.len() >= 3 {
                Some(
                    "Review large images for unnecessary layers, duplicate tags, and unused versions."
                        .to_string(),
                )
            } else {
                None
            },
        });
    }
}
