//! Structured agent configuration. Endpoint default comes from the schema crate.

use std::env;

use sc_telemetry_schema::{DEFAULT_GRPC_ENDPOINT, DEFAULT_STREAM_HZ, SCHEMA_TAG};

/// Agent runtime configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentConfig {
    pub mock: bool,
    pub endpoint: String,
    pub schema_tag: &'static str,
    pub stream_hz: u32,
}

impl AgentConfig {
    pub fn from_env_and_cli(
        mock_flag: bool,
        endpoint_override: Option<String>,
    ) -> Result<Self, String> {
        let mock = mock_flag || env_flag("AGENT_MOCK")?;
        let mut endpoint = match env::var("AGENT_ENDPOINT") {
            Ok(value) if !value.is_empty() => value,
            Ok(_) | Err(env::VarError::NotPresent) => DEFAULT_GRPC_ENDPOINT.to_string(),
            Err(err) => return Err(format!("AGENT_ENDPOINT: {err}")),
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

fn env_flag(key: &str) -> Result<bool, String> {
    match env::var(key) {
        Ok(value) => Ok(matches!(value.as_str(), "1" | "true" | "TRUE" | "yes")),
        Err(env::VarError::NotPresent) => Ok(false),
        Err(err) => Err(format!("{key}: {err}")),
    }
}
