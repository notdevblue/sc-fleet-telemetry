//! Typed client CLI parse failures.

/// CLI parse outcome.
#[derive(Debug, thiserror::Error)]
pub enum CliError {
    #[error("help requested")]
    Help,
    #[error("{flag} requires a host:port value")]
    MissingValue { flag: &'static str },
    #[error("unknown argument: {arg}")]
    UnknownArgument { arg: String },
}
