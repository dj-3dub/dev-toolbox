pub mod docker;
pub mod filesystem;
pub mod package;

use crate::models::{CommandResult, DockerHealth, Finding};
use std::collections::BTreeMap;

pub struct AnalysisContext<'a> {
    pub checks: &'a BTreeMap<String, CommandResult>,
    pub docker_present: bool,
    pub docker_health: Option<&'a DockerHealth>,
}

pub trait Analyzer {
    fn name(&self) -> &'static str;

    fn analyze(&self, context: &AnalysisContext<'_>, findings: &mut Vec<Finding>);
}
