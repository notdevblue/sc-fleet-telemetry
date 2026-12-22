//! Server runtime defaults. This is the only place these numbers and env keys are defined.

/// Default listen address for the server process.
pub const DEFAULT_BIND: &str = "0.0.0.0:3001";
/// Default concurrent rooms.
pub const DEFAULT_MAX_ROOMS: u32 = 8;
/// Default members per room.
pub const DEFAULT_MAX_MEMBERS_PER_ROOM: u32 = 64;
/// Default process-wide connections.
pub const DEFAULT_MAX_CONN: u32 = 256;
/// Default room tick rate.
pub const DEFAULT_TICK_HZ: u32 = 4;
/// Default per-connection send queue.
pub const DEFAULT_SEND_QUEUE_BYTES: u32 = 64 * 1024;
/// Soft RSS limit before refusing new rooms.
pub const DEFAULT_RSS_SOFT_LIMIT_BYTES: u64 = 384 * 1024 * 1024;
/// Hello must arrive within this many seconds.
pub const DEFAULT_HELLO_TIMEOUT_SECS: u32 = 5;
/// Publisher / viewer heartbeat interval.
pub const DEFAULT_HEARTBEAT_SECS: u32 = 5;
/// Idle seconds before a slot is marked stale.
pub const DEFAULT_STALE_AFTER_SECS: u32 = 15;
/// Idle seconds before a slot is marked disconnected.
pub const DEFAULT_DISCONNECT_AFTER_SECS: u32 = 30;
/// Clients refresh tickets on this interval.
pub const DEFAULT_REAUTH_INTERVAL_SECS: u32 = 45;
/// Close a socket after this many seconds without reauth.
pub const DEFAULT_REAUTH_GRACE_SECS: u32 = 90;
/// Session socket read timeout so the loop can drain outbound frames.
pub const DEFAULT_SESSION_READ_TIMEOUT_MS: u64 = 50;
/// Accept-loop sleep while the listener is idle.
pub const DEFAULT_ACCEPT_POLL_MS: u64 = 20;

/// Listen address.
pub const ENV_BIND: &str = "LIVE_BIND";
/// HMAC ticket secret. Required to start the listener.
pub const ENV_TICKET_SECRET: &str = "LIVE_TICKET_SECRET";
/// Room tick rate.
pub const ENV_TICK_HZ: &str = "LIVE_TICK_HZ";
/// Concurrent room cap.
pub const ENV_MAX_ROOMS: &str = "LIVE_MAX_ROOMS";
/// Members per room cap.
pub const ENV_MAX_MEMBERS_PER_ROOM: &str = "LIVE_MAX_MEMBERS_PER_ROOM";
/// Process-wide connection cap.
pub const ENV_MAX_CONN: &str = "LIVE_MAX_CONN";
/// Per-connection send queue bytes.
pub const ENV_SEND_QUEUE_BYTES: &str = "LIVE_SEND_QUEUE_BYTES";
/// Soft RSS limit in bytes.
pub const ENV_RSS_SOFT_LIMIT_BYTES: &str = "LIVE_RSS_SOFT_LIMIT_BYTES";
/// Hello timeout in seconds.
pub const ENV_HELLO_TIMEOUT_SECS: &str = "LIVE_HELLO_TIMEOUT_SECS";
/// Heartbeat interval in seconds.
pub const ENV_HEARTBEAT_SECS: &str = "LIVE_HEARTBEAT_SECS";
/// Stale threshold in seconds.
pub const ENV_STALE_AFTER_SECS: &str = "LIVE_STALE_AFTER_SECS";
/// Disconnect threshold in seconds.
pub const ENV_DISCONNECT_AFTER_SECS: &str = "LIVE_DISCONNECT_AFTER_SECS";
/// Reauth interval in seconds.
pub const ENV_REAUTH_INTERVAL_SECS: &str = "LIVE_REAUTH_INTERVAL_SECS";
/// Reauth grace in seconds.
pub const ENV_REAUTH_GRACE_SECS: &str = "LIVE_REAUTH_GRACE_SECS";
