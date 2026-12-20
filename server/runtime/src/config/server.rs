//! Structured server configuration. Values come from defaults, then env, then CLI.

use std::time::Duration;

use server_core::EngineLimits;
use shared_error::{Error, Result};

use super::defaults::{
    DEFAULT_ACCEPT_POLL_MS, DEFAULT_BIND, DEFAULT_DISCONNECT_AFTER_SECS, DEFAULT_HEARTBEAT_SECS,
    DEFAULT_HELLO_TIMEOUT_SECS, DEFAULT_MAX_CONN, DEFAULT_MAX_MEMBERS_PER_ROOM, DEFAULT_MAX_ROOMS,
    DEFAULT_REAUTH_GRACE_SECS, DEFAULT_REAUTH_INTERVAL_SECS, DEFAULT_RSS_SOFT_LIMIT_BYTES,
    DEFAULT_SEND_QUEUE_BYTES, DEFAULT_SESSION_READ_TIMEOUT_MS, DEFAULT_STALE_AFTER_SECS,
    DEFAULT_TICK_HZ, ENV_TICKET_SECRET,
};

/// Server runtime configuration. Bind, ticket secret, limits, and poll timeouts live only here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub bind: String,
    pub ticket_secret: Option<String>,
    pub limits: EngineLimits,
    pub session_read_timeout: Duration,
    pub accept_poll_interval: Duration,
}

impl ServerConfig {
    /// Engine caps filled from the runtime default table.
    pub fn default_limits() -> EngineLimits {
        EngineLimits {
            max_rooms: DEFAULT_MAX_ROOMS,
            max_members_per_room: DEFAULT_MAX_MEMBERS_PER_ROOM,
            max_connections: DEFAULT_MAX_CONN,
            tick_hz: DEFAULT_TICK_HZ,
            send_queue_bytes: DEFAULT_SEND_QUEUE_BYTES,
            rss_soft_limit_bytes: DEFAULT_RSS_SOFT_LIMIT_BYTES,
            hello_timeout_secs: DEFAULT_HELLO_TIMEOUT_SECS,
            heartbeat_secs: DEFAULT_HEARTBEAT_SECS,
            stale_after_secs: DEFAULT_STALE_AFTER_SECS,
            disconnect_after_secs: DEFAULT_DISCONNECT_AFTER_SECS,
            reauth_interval_secs: DEFAULT_REAUTH_INTERVAL_SECS,
            reauth_grace_secs: DEFAULT_REAUTH_GRACE_SECS,
        }
    }

    /// Bind, limits, and poll timeouts from the same default table. Ticket secret stays unset.
    pub fn from_defaults() -> Self {
        Self {
            bind: DEFAULT_BIND.to_string(),
            ticket_secret: None,
            limits: Self::default_limits(),
            session_read_timeout: Duration::from_millis(DEFAULT_SESSION_READ_TIMEOUT_MS),
            accept_poll_interval: Duration::from_millis(DEFAULT_ACCEPT_POLL_MS),
        }
    }

    pub fn require_ticket_secret(&self) -> Result<&str> {
        self.ticket_secret
            .as_deref()
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                Error::config(format!(
                    "{ENV_TICKET_SECRET} is required to start the listener"
                ))
            })
    }
}
