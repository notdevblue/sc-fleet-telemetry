//! Structured client configuration. Endpoint default comes from the adapter.

use std::env;

use adapter_starcitizen::{DEFAULT_GRPC_ENDPOINT, DEFAULT_STREAM_HZ, SCHEMA_TAG};

/// Local ticket secret shared with `server-runtime` when env is unset.
pub const DEFAULT_LOCAL_TICKET_SECRET: &str = "local-dev-ticket-secret";
/// Default relay address matching the server runtime default bind.
pub const DEFAULT_SERVER_ADDR: &str = "127.0.0.1:3001";
/// Default local demo room id.
pub const DEFAULT_ROOM_ID: &str = "local-demo";

/// Client runtime configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientConfig {
    pub mock: bool,
    pub endpoint: String,
    pub schema_tag: &'static str,
    pub stream_hz: u32,
    pub server: Option<String>,
    pub publisher: bool,
    pub room_id: String,
    pub callsign: String,
    pub member_id: String,
    pub ticket_secret: String,
}

impl ClientConfig {
    pub fn from_env_and_cli(
        mock_flag: bool,
        endpoint_override: Option<String>,
        server_override: Option<String>,
        role_override: Option<String>,
        room_override: Option<String>,
        name_override: Option<String>,
    ) -> Result<Self, String> {
        let mock = mock_flag || env_flag("CLIENT_MOCK")?;
        let mut endpoint = match env::var("CLIENT_ENDPOINT") {
            Ok(value) if !value.is_empty() => value,
            Ok(_) | Err(env::VarError::NotPresent) => DEFAULT_GRPC_ENDPOINT.to_string(),
            Err(err) => return Err(format!("CLIENT_ENDPOINT: {err}")),
        };
        if let Some(value) = endpoint_override {
            endpoint = value;
        }

        let mut server = match env::var("CLIENT_SERVER") {
            Ok(value) if !value.is_empty() => Some(value),
            Ok(_) | Err(env::VarError::NotPresent) => None,
            Err(err) => return Err(format!("CLIENT_SERVER: {err}")),
        };
        if let Some(value) = server_override {
            server = Some(value);
        }

        let role = role_override
            .or_else(|| {
                env::var("CLIENT_ROLE")
                    .ok()
                    .filter(|value| !value.is_empty())
            })
            .unwrap_or_else(|| {
                if mock {
                    "pub".to_string()
                } else {
                    "sub".to_string()
                }
            });
        let publisher = match role.as_str() {
            "pub" | "publisher" => true,
            "sub" | "viewer" => false,
            other => return Err(format!("invalid role: {other}")),
        };

        let room_id = room_override
            .or_else(|| {
                env::var("CLIENT_ROOM")
                    .ok()
                    .filter(|value| !value.is_empty())
            })
            .unwrap_or_else(|| DEFAULT_ROOM_ID.to_string());
        let callsign = name_override
            .or_else(|| {
                env::var("CLIENT_NAME")
                    .ok()
                    .filter(|value| !value.is_empty())
            })
            .unwrap_or_else(|| {
                if publisher {
                    "mock-pub".to_string()
                } else {
                    "mock-sub".to_string()
                }
            });
        let member_id = env::var("CLIENT_MEMBER_ID")
            .ok()
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| callsign.clone());
        let ticket_secret = match env::var("LIVE_TICKET_SECRET") {
            Ok(value) if !value.is_empty() => value,
            Ok(_) | Err(env::VarError::NotPresent) => DEFAULT_LOCAL_TICKET_SECRET.to_string(),
            Err(err) => return Err(format!("LIVE_TICKET_SECRET: {err}")),
        };

        Ok(Self {
            mock,
            endpoint,
            schema_tag: SCHEMA_TAG,
            stream_hz: DEFAULT_STREAM_HZ,
            server,
            publisher,
            room_id,
            callsign,
            member_id,
            ticket_secret,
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
