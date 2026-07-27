use clap::{Parser, ValueEnum};

#[derive(Debug, Parser)]
#[command(
    name = "net-triage",
    version,
    about = "Run structured network diagnostics against a target"
)]
pub struct Cli {
    /// Hostname or IP address to inspect.
    pub target: String,

    /// TCP port to test.
    #[arg(short, long, default_value_t = 443)]
    pub port: u16,

    /// Output format.
    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    pub format: OutputFormat,

    /// Per-check timeout in seconds.
    #[arg(long, default_value_t = 5)]
    pub timeout: u64,

    /// Skip the external MTR path-quality check.
    #[arg(long)]
    pub no_mtr: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
}
