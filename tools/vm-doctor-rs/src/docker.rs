use crate::models::{CommandResult, DockerHealth, LargeImage};
use std::collections::BTreeMap;

pub fn parse_size_to_bytes(input: &str) -> u64 {
    let normalized = input.trim().to_uppercase();

    let split_at = normalized
        .find(|character: char| !character.is_ascii_digit() && character != '.')
        .unwrap_or(normalized.len());

    let (number, unit) = normalized.split_at(split_at);

    let Ok(value) = number.parse::<f64>() else {
        return 0;
    };

    let multiplier = match unit.trim() {
        "B" => 1,
        "KB" => 1024,
        "MB" => 1024_u64.pow(2),
        "GB" => 1024_u64.pow(3),
        "TB" => 1024_u64.pow(4),
        "PB" => 1024_u64.pow(5),
        _ => return 0,
    };

    (value * multiplier as f64) as u64
}

/// Summarize Docker disk usage, or `None` if the commands it depends on
/// failed: their empty output would otherwise look like a clean host.
pub fn docker_health_summary(results: &BTreeMap<String, CommandResult>) -> Option<DockerHealth> {
    let stdout_of = |name: &str| {
        results
            .get(name)
            .filter(|result| result.rc == 0)
            .map(|result| result.stdout.as_str())
    };

    let docker_df = stdout_of("docker_df")?;
    let docker_exited = stdout_of("docker_exited")?;

    let mut build_cache_human = String::from("0B");
    let mut large_images = Vec::new();

    for line in docker_df.lines() {
        if let Some(value) = line.split("Build cache usage:").nth(1) {
            build_cache_human = value.trim().to_string();
            break;
        }
    }

    let exited_containers = docker_exited
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .count();

    let mut in_images_section = false;

    for line in docker_df.lines() {
        let trimmed = line.trim();

        // Start at the table header: a blank line separates it from the
        // "Images space usage:" title, and a blank line also ends the table.
        if trimmed.starts_with("REPOSITORY") {
            in_images_section = true;
            continue;
        }

        if in_images_section && trimmed.is_empty() {
            break;
        }

        if !in_images_section {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();

        // CREATED varies in width ("5 days ago", "About an hour ago"), so find
        // SIZE from the end: SIZE, SHARED SIZE, UNIQUE SIZE, CONTAINERS.
        if parts.len() >= 8 {
            let size = parts[parts.len() - 4];

            if parse_size_to_bytes(size) >= 1024_u64.pow(3) {
                large_images.push(LargeImage {
                    image: format!("{}:{}", parts[0], parts[1]),
                    size: size.to_string(),
                });
            }
        }
    }

    let build_cache_bytes = parse_size_to_bytes(&build_cache_human);
    let mut warnings = Vec::new();

    if build_cache_bytes >= 5 * 1024_u64.pow(3) {
        warnings.push(format!(
            "Large Docker build cache detected: {build_cache_human}"
        ));
    }

    if exited_containers >= 3 {
        warnings.push(format!(
            "Multiple exited containers detected: {exited_containers}"
        ));
    }

    if large_images.len() >= 3 {
        warnings.push(format!(
            "Several large Docker images detected: {}",
            large_images.len()
        ));
    }

    Some(DockerHealth {
        build_cache_bytes,
        build_cache_human,
        exited_containers,
        large_images,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::{docker_health_summary, parse_size_to_bytes};
    use crate::models::CommandResult;
    use std::collections::BTreeMap;

    fn result(rc: i32, stdout: &str) -> CommandResult {
        CommandResult {
            cmd: String::new(),
            rc,
            stdout: stdout.into(),
            stderr: String::new(),
        }
    }

    #[test]
    fn finds_large_images_whatever_the_age_format() {
        let df = "\
Images space usage:

REPOSITORY        TAG      IMAGE ID       CREATED             SIZE      SHARED SIZE   UNIQUE SIZE   CONTAINERS
grafana/grafana   13.4.1   ca9c9910888f   5 days ago          1.47GB    8.431MB       1.466GB       0
toolbox-kali      latest   0123456789ab   About an hour ago   4.2GB     0B            4.2GB         1
grafana/loki      3.7.11   ba9876543210   2 weeks ago         166MB     0B            166MB         0

Build cache usage: 3.441GB
";
        let health = docker_health_summary(&BTreeMap::from([
            ("docker_df".into(), result(0, df)),
            ("docker_exited".into(), result(0, "NAMES STATUS IMAGE")),
        ]))
        .unwrap();

        let images = health
            .large_images
            .iter()
            .map(|image| (image.image.as_str(), image.size.as_str()))
            .collect::<Vec<_>>();

        assert_eq!(
            images,
            [
                ("grafana/grafana:13.4.1", "1.47GB"),
                ("toolbox-kali:latest", "4.2GB")
            ]
        );
        assert_eq!(health.build_cache_human, "3.441GB");
    }

    #[test]
    fn no_summary_when_docker_commands_fail() {
        let failed = BTreeMap::from([
            ("docker_df".into(), result(1, "")),
            ("docker_exited".into(), result(1, "")),
        ]);
        assert!(docker_health_summary(&failed).is_none());
    }

    #[test]
    fn parses_docker_sizes() {
        assert_eq!(parse_size_to_bytes("32B"), 32);
        assert_eq!(parse_size_to_bytes("1KB"), 1024);
        assert_eq!(parse_size_to_bytes("1.5GB"), 1_610_612_736);
    }

    #[test]
    fn invalid_size_returns_zero() {
        assert_eq!(parse_size_to_bytes("unknown"), 0);
        assert_eq!(parse_size_to_bytes(""), 0);
    }
}
