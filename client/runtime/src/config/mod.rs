//! Structured client configuration. Endpoint default comes from the adapter.

use std::env;

use adapter_starcitizen::{DEFAULT_GRPC_ENDPOINT, DEFAULT_STREAM_HZ, SCHEMA_TAG};
use shared_error::{Error, Result};

/// Client runtime configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientConfig {
    pub mock: bool,
    pub endpoint: String,
    pub schema_tag: &'static str,
    pub stream_hz: u32,
}

impl ClientConfig {
    pub fn from_env_and_cli(mock_flag: bool, endpoint_override: Option<String>) -> Result<Self> {
        let mock = mock_flag || env_flag("CLIENT_MOCK")?;
        let mut endpoint = match env::var("CLIENT_ENDPOINT") {
            Ok(value) if !value.is_empty() => value,
            Ok(_) | Err(env::VarError::NotPresent) => DEFAULT_GRPC_ENDPOINT.to_string(),
            Err(err) => return Err(Error::config(format!("CLIENT_ENDPOINT: {err}"))),
        };
        if let Some(value) = endpoint_override {
            endpoint = value;
        }

        Ok(Self {
            mock,
            endpoint,
            schema_tag: SCHEMA_TAG,
            stream_hz: DEFAULT_STREAM_HZ,
        })
    }
}

fn env_flag(key: &str) -> Result<bool> {
    match env::var(key) {
        Ok(value) => Ok(matches!(value.as_str(), "1" | "true" | "TRUE" | "yes")),
        Err(env::VarError::NotPresent) => Ok(false),
        Err(err) => Err(Error::config(format!("{key}: {err}"))),
    }
}
