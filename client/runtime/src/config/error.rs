//! Typed failures while loading `ClientConfig`.

/// Failures while reading client environment values.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("{key}: {source}")]
    Env {
        key: &'static str,
        #[source]
        source: std::env::VarError,
    },
}
