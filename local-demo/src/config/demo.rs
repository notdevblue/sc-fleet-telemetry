//! Structured local-demo configuration assembled from defaults and server limits.

use server_core::EngineLimits;
use server_runtime::config::{
    DEFAULT_DISCONNECT_AFTER_SECS, DEFAULT_HEARTBEAT_SECS, DEFAULT_HELLO_TIMEOUT_SECS,
    DEFAULT_MAX_CONN, DEFAULT_MAX_MEMBERS_PER_ROOM, DEFAULT_MAX_ROOMS, DEFAULT_REAUTH_GRACE_SECS,
    DEFAULT_REAUTH_INTERVAL_SECS, DEFAULT_RSS_SOFT_LIMIT_BYTES, DEFAULT_SEND_QUEUE_BYTES,
    DEFAULT_STALE_AFTER_SECS, DEFAULT_TICK_HZ,
};
use server_runtime::ServerConfig;

use super::defaults::{DEMO_BIND, DEMO_TICKET_SECRET};

/// Demo process configuration. Server bind and ticket secret come from here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemoConfig {
    pub server: ServerConfig,
    pub room_id: String,
}

impl DemoConfig {
    pub fn load() -> Self {
        Self {
            server: ServerConfig {
                bind: DEMO_BIND.to_string(),
                ticket_secret: Some(DEMO_TICKET_SECRET.to_string()),
                limits: demo_limits(),
            },
            room_id: super::defaults::DEMO_ROOM_ID.to_string(),
        }
    }
}

fn demo_limits() -> EngineLimits {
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
