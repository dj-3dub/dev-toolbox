use clap::Parser;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "vm-doctor",
    version,
    about = "Cross-distribution VM hygiene and Docker audit"
)]
pub struct Cli {
    /// Run checks remotely through SSH. With --compare, selects whose reports to compare.
    #[arg(long)]
    pub host: Option<String>,

    /// Directory where reports are written or compared.
    #[arg(long, default_value = "reports-rust")]
    pub outdir: PathBuf,

    /// Compare the newest two JSON reports for one target and exit.
    /// Defaults to the target of the most recent report.
    #[arg(long)]
    pub compare: bool,
}
