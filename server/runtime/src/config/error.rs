//! Typed failures while loading or validating `ServerConfig`.

/// Failures while reading environment values or required server settings.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("{key}: {source}")]
    Env {
        key: &'static str,
        #[source]
        source: std::env::VarError,
    },
    #[error("{key}: invalid value `{value}`")]
    Invalid { key: &'static str, value: String },
    #[error("LIVE_TICKET_SECRET is required to start the listener")]
    MissingTicketSecret,
}
