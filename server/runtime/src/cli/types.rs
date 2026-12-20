//! Parsed server command line.

/// Parsed server command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cli {
    pub health: bool,
    pub bind: Option<String>,
    pub tick_hz: Option<u32>,
}

/// CLI parse outcome.
#[derive(Debug)]
pub enum CliError {
    Help,
    Message(String),
}
