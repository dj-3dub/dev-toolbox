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

    /// HTTP check scheme. `auto` probes HTTPS on 443/8443, HTTP on
    /// 80/8000/8080, and skips the check on any other port.
    #[arg(long, value_enum, default_value_t = HttpScheme::Auto)]
    pub http: HttpScheme,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum HttpScheme {
    Auto,
    Http,
    Https,
    None,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
}
