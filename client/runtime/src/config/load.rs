//! Load `ClientConfig` from defaults, environment, and CLI overrides.

use adapter_starcitizen::{DEFAULT_GRPC_ENDPOINT, DEFAULT_STREAM_HZ, SCHEMA_TAG};

use super::client::ClientConfig;
use super::defaults::DEFAULT_CLIENT_VERSION;
use super::env::{env_flag, env_or};

impl ClientConfig {
    pub fn from_env_and_cli(
        mock_flag: bool,
        endpoint_override: Option<String>,
    ) -> Result<Self, String> {
        let mock = mock_flag || env_flag("CLIENT_MOCK")?;
        let mut endpoint = env_or("CLIENT_ENDPOINT", DEFAULT_GRPC_ENDPOINT.to_string())?;
        if let Some(value) = endpoint_override {
            endpoint = value;
        }

        Ok(Self {
            mock,
            endpoint,
            schema_tag: SCHEMA_TAG,
            stream_hz: DEFAULT_STREAM_HZ,
            live_endpoint: env_or("CLIENT_LIVE_ENDPOINT", String::new())?,
            client_version: DEFAULT_CLIENT_VERSION.to_string(),
        })
    }
}
