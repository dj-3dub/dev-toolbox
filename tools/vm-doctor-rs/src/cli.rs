use clap::Parser;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "vm-doctor",
    version,
    about = "Cross-distribution VM hygiene and Docker audit"
)]
pub struct Cli {
    /// Run checks remotely through SSH.
    #[arg(long)]
    pub host: Option<String>,

    /// Directory where reports are written.
    #[arg(long, default_value = "reports")]
    pub outdir: PathBuf,
}
