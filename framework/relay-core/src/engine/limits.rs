//! Runtime engine limits. Numeric defaults are owned by the relay app config.

/// Caps applied by the room engine. Callers fill this from structured config.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineLimits {
    pub max_rooms: u32,
    pub max_members_per_room: u32,
    pub max_connections: u32,
    pub tick_hz: u32,
    pub send_queue_bytes: u32,
    pub rss_soft_limit_bytes: u64,
    pub hello_timeout_secs: u32,
    pub heartbeat_secs: u32,
    pub stale_after_secs: u32,
    pub disconnect_after_secs: u32,
    pub reauth_interval_secs: u32,
    pub reauth_grace_secs: u32,
    pub max_summary_payload: u32,
    pub max_event_payload: u32,
    pub max_detail_payload: u32,
    pub max_snapshot_payload: u32,
}
