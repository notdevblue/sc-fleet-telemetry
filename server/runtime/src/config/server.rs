//! Structured server configuration. Values come from defaults, then env, then CLI.

use server_core::EngineLimits;

/// Server runtime configuration. Bind, ticket secret, and limits live only here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub bind: String,
    pub ticket_secret: Option<String>,
    pub limits: EngineLimits,
}

impl ServerConfig {
    pub fn require_ticket_secret(&self) -> Result<&str, String> {
        self.ticket_secret
            .as_deref()
            .filter(|value| !value.is_empty())
            .ok_or_else(|| "LIVE_TICKET_SECRET is required to start the listener".to_string())
    }
}
