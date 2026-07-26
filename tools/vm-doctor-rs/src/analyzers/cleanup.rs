use super::{AnalysisContext, Analyzer};
use crate::models::{Finding, Severity};

pub struct CleanupAnalyzer;

impl Analyzer for CleanupAnalyzer {
    fn name(&self) -> &'static str {
        "cleanup"
    }

    fn analyze(&self, context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
        if !context.docker_present {
            return;
        }

        analyze_dangling_images(context, findings);
        analyze_exited_containers(context, findings);
        analyze_unused_volumes(context, findings);
        analyze_build_cache(context, findings);
    }
}

fn analyze_dangling_images(context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
    let Some(result) = context.docker.get("docker_dangling_images") else {
        return;
    };

    if result.rc != 0 {
        findings.push(Finding {
            category: "cleanup".to_string(),
            name: "dangling_images".to_string(),
            severity: Severity::Warn,
            summary: "Unable to inspect dangling Docker images".to_string(),
            recommendation: Some(
                "Run `docker image ls --filter dangling=true` manually.".to_string(),
            ),
        });

        return;
    }

    let count = count_table_rows(&result.stdout);

    if count == 0 {
        findings.push(Finding {
            category: "cleanup".to_string(),
            name: "dangling_images".to_string(),
            severity: Severity::Pass,
            summary: "No dangling Docker images detected".to_string(),
            recommendation: None,
        });
    } else {
        findings.push(Finding {
            category: "cleanup".to_string(),
            name: "dangling_images".to_string(),
            severity: Severity::Info,
            summary: format!("{count} dangling Docker images can be reviewed"),
            recommendation: Some(
                "Review with `docker image ls --filter dangling=true`; remove unused dangling images with `docker image prune`."
                    .to_string(),
            ),
        });
    }
}

fn analyze_exited_containers(context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
    let Some(result) = context.docker.get("docker_exited") else {
        return;
    };

    if result.rc != 0 {
        return;
    }

    let names = table_first_column(&result.stdout);
    let count = names.len();

    if count == 0 {
        findings.push(Finding {
            category: "cleanup".to_string(),
            name: "exited_containers".to_string(),
            severity: Severity::Pass,
            summary: "No exited Docker containers require review".to_string(),
            recommendation: None,
        });

        return;
    }

    findings.push(Finding {
        category: "cleanup".to_string(),
        name: "exited_containers".to_string(),
        severity: Severity::Info,
        summary: format!(
            "{count} exited Docker containers detected: {}",
            names.join(", ")
        ),
        recommendation: Some(
            "Inspect them with `docker ps -a --filter status=exited`; remove unused containers with `docker container prune`."
                .to_string(),
        ),
    });
}

fn analyze_unused_volumes(context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
    let Some(result) = context.docker.get("docker_dangling_vols") else {
        return;
    };

    if result.rc != 0 {
        return;
    }

    let count = count_table_rows(&result.stdout);

    if count == 0 {
        findings.push(Finding {
            category: "cleanup".to_string(),
            name: "unused_volumes".to_string(),
            severity: Severity::Pass,
            summary: "No unused Docker volumes detected".to_string(),
            recommendation: None,
        });
    } else {
        findings.push(Finding {
            category: "cleanup".to_string(),
            name: "unused_volumes".to_string(),
            severity: Severity::Warn,
            summary: format!("{count} unused Docker volumes require review"),
            recommendation: Some(
                "Inspect with `docker volume ls --filter dangling=true`. Confirm volumes contain no required data before using `docker volume prune`."
                    .to_string(),
            ),
        });
    }
}

fn analyze_build_cache(context: &AnalysisContext<'_>, findings: &mut Vec<Finding>) {
    let Some(health) = context.docker_health else {
        return;
    };

    let one_gib = 1024_u64.pow(3);

    if health.build_cache_bytes < one_gib {
        findings.push(Finding {
            category: "cleanup".to_string(),
            name: "build_cache".to_string(),
            severity: Severity::Pass,
            summary: format!("Docker build cache is {}", health.build_cache_human),
            recommendation: None,
        });

        return;
    }

    let severity = if health.build_cache_bytes >= 10 * one_gib {
        Severity::Warn
    } else {
        Severity::Info
    };

    findings.push(Finding {
        category: "cleanup".to_string(),
        name: "build_cache".to_string(),
        severity,
        summary: format!(
            "{} of Docker build cache may contain reclaimable data",
            health.build_cache_human
        ),
        recommendation: Some(
            "Review cache usage with `docker builder du`; reclaim unused cache with `docker builder prune`."
                .to_string(),
        ),
    });
}

fn count_table_rows(output: &str) -> usize {
    output
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .count()
}

fn table_first_column(output: &str) -> Vec<String> {
    output
        .lines()
        .skip(1)
        .filter_map(|line| line.split_whitespace().next())
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{count_table_rows, table_first_column};

    #[test]
    fn counts_docker_table_rows() {
        let output = "\
REPOSITORY   TAG       IMAGE ID   SIZE
<none>       <none>    abc123     146MB
<none>       <none>    def456     474MB
";

        assert_eq!(count_table_rows(output), 2);
    }

    #[test]
    fn extracts_container_names() {
        let output = "\
NAMES       STATUS                  IMAGE
prunemate   Exited (0) 8 days ago   example/image
old-job     Exited (1) 2 days ago   example/job
";

        assert_eq!(table_first_column(output), vec!["prunemate", "old-job"]);
    }
}
