use serde::Serialize;
use std::net::IpAddr;

#[derive(Debug, Serialize)]
pub struct CheckResult {
    pub check: String,
    pub status: Status,
    pub duration_ms: u128,
    pub message: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Pass,
    Warn,
    Fail,
    Skip,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub target: String,
    pub port: u16,
    pub resolved_addresses: Vec<IpAddr>,
    pub checks: Vec<CheckResult>,
}
