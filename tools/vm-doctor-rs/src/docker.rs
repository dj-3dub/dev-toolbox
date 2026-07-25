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

pub fn docker_health_summary(results: &BTreeMap<String, CommandResult>) -> DockerHealth {
    let docker_df = results
        .get("docker_df")
        .map(|result| result.stdout.as_str())
        .unwrap_or_default();

    let docker_exited = results
        .get("docker_exited")
        .map(|result| result.stdout.as_str())
        .unwrap_or_default();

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

        if trimmed == "Images space usage:" {
            in_images_section = true;
            continue;
        }

        if in_images_section && trimmed.is_empty() {
            break;
        }

        if !in_images_section || trimmed.starts_with("REPOSITORY") {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();

        if parts.len() >= 6 {
            let size = parts[5];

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

    DockerHealth {
        build_cache_bytes,
        build_cache_human,
        exited_containers,
        large_images,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::parse_size_to_bytes;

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
