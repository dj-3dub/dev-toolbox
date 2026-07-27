pub mod cleanup;
pub mod docker;
pub mod filesystem;
pub mod journal;
pub mod memory;
pub mod package;
pub mod performance;
pub mod service;
pub mod storage;

use crate::models::{CommandResult, DockerHealth, Finding};
use std::collections::BTreeMap;

pub struct AnalysisContext<'a> {
    pub checks: &'a BTreeMap<String, CommandResult>,
    pub docker: &'a BTreeMap<String, CommandResult>,
    pub docker_present: bool,
    pub docker_health: Option<&'a DockerHealth>,
}

pub trait Analyzer {
    fn name(&self) -> &'static str;

    fn analyze(&self, context: &AnalysisContext<'_>, findings: &mut Vec<Finding>);
}
