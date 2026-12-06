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

    /// Per-command timeout in seconds; slow checks are killed and reported
    /// with rc=124.
    #[arg(long, default_value_t = 60, value_parser = clap::value_parser!(u64).range(1..))]
    pub timeout: u64,

    /// Also write Prometheus metrics to this file, for node-exporter's
    /// textfile collector (e.g. /var/lib/node_exporter/textfile/vm_doctor.prom).
    #[arg(long, value_name = "PATH")]
    pub textfile: Option<PathBuf>,

    /// Compare the newest two JSON reports for one target and exit.
    /// Defaults to the target of the most recent report.
    #[arg(long)]
    pub compare: bool,
}
