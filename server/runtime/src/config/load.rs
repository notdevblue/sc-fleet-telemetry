//! Load `ServerConfig` from defaults, environment, and CLI overrides.

use std::env;

use server_core::EngineLimits;
use shared_error::{Error, Result};

use super::defaults::*;
use super::server::ServerConfig;

impl ServerConfig {
    pub fn from_env_and_cli(
        bind_override: Option<String>,
        tick_hz_override: Option<u32>,
    ) -> Result<Self> {
        let mut config = Self::from_defaults();
        config.bind = env_or(ENV_BIND, config.bind)?;
        if let Some(value) = bind_override {
            config.bind = value;
        }

        let mut tick_hz = env_parse(ENV_TICK_HZ, config.limits.tick_hz)?;
        if let Some(value) = tick_hz_override {
            tick_hz = value;
        }

        config.ticket_secret = env_optional(ENV_TICKET_SECRET)?;
        config.limits = load_limits(tick_hz)?;
        Ok(config)
    }
}

fn load_limits(tick_hz: u32) -> Result<EngineLimits> {
    let mut limits = ServerConfig::default_limits();
    limits.max_rooms = env_parse(ENV_MAX_ROOMS, limits.max_rooms)?;
    limits.max_members_per_room = env_parse(ENV_MAX_MEMBERS_PER_ROOM, limits.max_members_per_room)?;
    limits.max_connections = env_parse(ENV_MAX_CONN, limits.max_connections)?;
    limits.tick_hz = tick_hz;
    limits.send_queue_bytes = env_parse(ENV_SEND_QUEUE_BYTES, limits.send_queue_bytes)?;
    limits.rss_soft_limit_bytes = env_parse(ENV_RSS_SOFT_LIMIT_BYTES, limits.rss_soft_limit_bytes)?;
    limits.hello_timeout_secs = env_parse(ENV_HELLO_TIMEOUT_SECS, limits.hello_timeout_secs)?;
    limits.heartbeat_secs = env_parse(ENV_HEARTBEAT_SECS, limits.heartbeat_secs)?;
    limits.stale_after_secs = env_parse(ENV_STALE_AFTER_SECS, limits.stale_after_secs)?;
    limits.disconnect_after_secs =
        env_parse(ENV_DISCONNECT_AFTER_SECS, limits.disconnect_after_secs)?;
    limits.reauth_interval_secs = env_parse(ENV_REAUTH_INTERVAL_SECS, limits.reauth_interval_secs)?;
    limits.reauth_grace_secs = env_parse(ENV_REAUTH_GRACE_SECS, limits.reauth_grace_secs)?;
    Ok(limits)
}

fn env_or(key: &str, default: String) -> Result<String> {
    match env::var(key) {
        Ok(value) if !value.is_empty() => Ok(value),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(default),
        Err(err) => Err(Error::config(format!("{key}: {err}"))),
    }
}

fn env_parse<T>(key: &str, default: T) -> Result<T>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    match env::var(key) {
        Ok(value) if !value.is_empty() => value
            .parse()
            .map_err(|err| Error::config(format!("{key}: {err}"))),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(default),
        Err(err) => Err(Error::config(format!("{key}: {err}"))),
    }
}

fn env_optional(key: &str) -> Result<Option<String>> {
    match env::var(key) {
        Ok(value) if !value.is_empty() => Ok(Some(value)),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(None),
        Err(err) => Err(Error::config(format!("{key}: {err}"))),
    }
}
