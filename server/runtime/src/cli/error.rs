//! Typed server CLI parse failures.

/// CLI parse outcome.
#[derive(Debug, thiserror::Error)]
pub enum CliError {
    #[error("help requested")]
    Help,
    #[error("{flag} requires a value")]
    MissingValue { flag: &'static str },
    #[error("invalid --tick-hz value: {value}")]
    InvalidTickHz { value: String },
    #[error("unknown argument: {arg}")]
    UnknownArgument { arg: String },
}
