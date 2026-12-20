//! CLI parse outcome.

/// CLI parse outcome.
#[derive(Debug)]
pub enum CliError {
    Help,
    Message(String),
}
