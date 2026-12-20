//! Parsed server command line.

/// Parsed server command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cli {
    pub health: bool,
    pub bind: Option<String>,
    pub tick_hz: Option<u32>,
}

/// CLI parse outcome. `--help` is control flow, not a failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliParse {
    Help,
    Run(Cli),
}
