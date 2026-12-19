//! Structured server configuration and the only runtime default table.

mod defaults;

use std::env;

use server_core::EngineLimits;

pub use defaults::*;

/// Server runtime configuration. Values come from defaults, then env, then CLI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub bind: String,
    pub ticket_secret: Option<String>,
    pub limits: EngineLimits,
}

impl ServerConfig {
    pub fn from_env_and_cli(
        bind_override: Option<String>,
        tick_hz_override: Option<u32>,
    ) -> Result<Self, String> {
        let mut bind = env_or("LIVE_BIND", DEFAULT_BIND.to_string())?;
        if let Some(value) = bind_override {
            bind = value;
        }

        let mut tick_hz = env_parse("LIVE_TICK_HZ", DEFAULT_TICK_HZ)?;
        if let Some(value) = tick_hz_override {
            tick_hz = value;
        }

        let limits = EngineLimits {
            max_rooms: env_parse("LIVE_MAX_ROOMS", DEFAULT_MAX_ROOMS)?,
            max_members_per_room: env_parse(
                "LIVE_MAX_MEMBERS_PER_ROOM",
                DEFAULT_MAX_MEMBERS_PER_ROOM,
            )?,
            max_connections: env_parse("LIVE_MAX_CONN", DEFAULT_MAX_CONN)?,
            tick_hz,
            send_queue_bytes: env_parse("LIVE_SEND_QUEUE_BYTES", DEFAULT_SEND_QUEUE_BYTES)?,
            rss_soft_limit_bytes: env_parse(
                "LIVE_RSS_SOFT_LIMIT_BYTES",
                DEFAULT_RSS_SOFT_LIMIT_BYTES,
            )?,
            hello_timeout_secs: env_parse("LIVE_HELLO_TIMEOUT_SECS", DEFAULT_HELLO_TIMEOUT_SECS)?,
            heartbeat_secs: env_parse("LIVE_HEARTBEAT_SECS", DEFAULT_HEARTBEAT_SECS)?,
            stale_after_secs: env_parse("LIVE_STALE_AFTER_SECS", DEFAULT_STALE_AFTER_SECS)?,
            disconnect_after_secs: env_parse(
                "LIVE_DISCONNECT_AFTER_SECS",
                DEFAULT_DISCONNECT_AFTER_SECS,
            )?,
            reauth_interval_secs: env_parse(
                "LIVE_REAUTH_INTERVAL_SECS",
                DEFAULT_REAUTH_INTERVAL_SECS,
            )?,
            reauth_grace_secs: env_parse("LIVE_REAUTH_GRACE_SECS", DEFAULT_REAUTH_GRACE_SECS)?,
        };

        let ticket_secret = match env::var("LIVE_TICKET_SECRET") {
            Ok(value) if !value.is_empty() => value,
            Ok(_) | Err(env::VarError::NotPresent) => DEFAULT_LOCAL_TICKET_SECRET.to_string(),
            Err(err) => return Err(format!("LIVE_TICKET_SECRET: {err}")),
        };

        Ok(Self {
            bind,
            ticket_secret: Some(ticket_secret),
            limits,
        })
    }
}

fn env_or(key: &str, default: String) -> Result<String, String> {
    match env::var(key) {
        Ok(value) if !value.is_empty() => Ok(value),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(default),
        Err(err) => Err(format!("{key}: {err}")),
    }
}

fn env_parse<T>(key: &str, default: T) -> Result<T, String>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    match env::var(key) {
        Ok(value) if !value.is_empty() => value.parse().map_err(|err| format!("{key}: {err}")),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(default),
        Err(err) => Err(format!("{key}: {err}")),
    }
}
