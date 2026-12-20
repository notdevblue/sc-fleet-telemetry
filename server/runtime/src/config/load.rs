//! Load `ServerConfig` from defaults, environment, and CLI overrides.

use server_core::EngineLimits;

use super::defaults::*;
use super::env::{env_optional, env_or, env_parse};
use super::error::ConfigError;
use super::server::ServerConfig;

impl ServerConfig {
    pub fn from_env_and_cli(
        bind_override: Option<String>,
        tick_hz_override: Option<u32>,
    ) -> Result<Self, ConfigError> {
        let mut bind = env_or("LIVE_BIND", DEFAULT_BIND.to_string())?;
        if let Some(value) = bind_override {
            bind = value;
        }

        let mut tick_hz = env_parse("LIVE_TICK_HZ", DEFAULT_TICK_HZ)?;
        if let Some(value) = tick_hz_override {
            tick_hz = value;
        }

        Ok(Self {
            bind,
            ticket_secret: env_optional("LIVE_TICKET_SECRET")?,
            limits: load_limits(tick_hz)?,
        })
    }
}

fn load_limits(tick_hz: u32) -> Result<EngineLimits, ConfigError> {
    Ok(EngineLimits {
        max_rooms: env_parse("LIVE_MAX_ROOMS", DEFAULT_MAX_ROOMS)?,
        max_members_per_room: env_parse("LIVE_MAX_MEMBERS_PER_ROOM", DEFAULT_MAX_MEMBERS_PER_ROOM)?,
        max_connections: env_parse("LIVE_MAX_CONN", DEFAULT_MAX_CONN)?,
        tick_hz,
        send_queue_bytes: env_parse("LIVE_SEND_QUEUE_BYTES", DEFAULT_SEND_QUEUE_BYTES)?,
        rss_soft_limit_bytes: env_parse("LIVE_RSS_SOFT_LIMIT_BYTES", DEFAULT_RSS_SOFT_LIMIT_BYTES)?,
        hello_timeout_secs: env_parse("LIVE_HELLO_TIMEOUT_SECS", DEFAULT_HELLO_TIMEOUT_SECS)?,
        heartbeat_secs: env_parse("LIVE_HEARTBEAT_SECS", DEFAULT_HEARTBEAT_SECS)?,
        stale_after_secs: env_parse("LIVE_STALE_AFTER_SECS", DEFAULT_STALE_AFTER_SECS)?,
        disconnect_after_secs: env_parse(
            "LIVE_DISCONNECT_AFTER_SECS",
            DEFAULT_DISCONNECT_AFTER_SECS,
        )?,
        reauth_interval_secs: env_parse("LIVE_REAUTH_INTERVAL_SECS", DEFAULT_REAUTH_INTERVAL_SECS)?,
        reauth_grace_secs: env_parse("LIVE_REAUTH_GRACE_SECS", DEFAULT_REAUTH_GRACE_SECS)?,
    })
}
