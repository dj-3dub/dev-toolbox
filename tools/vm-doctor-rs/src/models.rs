use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CommandResult {
    pub cmd: String,
    pub rc: i32,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Metadata {
    pub target: String,
    pub timestamp: String,
    pub os_id: String,
    pub is_debian: bool,
    pub is_rhel: bool,
    pub docker_present: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LargeImage {
    pub image: String,
    pub size: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DockerHealth {
    pub build_cache_bytes: u64,
    pub build_cache_human: String,
    pub exited_containers: usize,
    pub large_images: Vec<LargeImage>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Pass,
    Info,
    Warn,
    Fail,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Finding {
    pub category: String,
    pub name: String,
    pub severity: Severity,
    pub summary: String,
    pub recommendation: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct HealthSummary {
    pub score: u8,
    pub pass: usize,
    pub info: usize,
    pub warn: usize,
    pub fail: usize,
    pub findings: Vec<Finding>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DoctorReport {
    pub meta: Metadata,
    pub checks: BTreeMap<String, CommandResult>,
    pub docker: BTreeMap<String, CommandResult>,
    pub docker_health: Option<DockerHealth>,
    pub health: HealthSummary,
}
