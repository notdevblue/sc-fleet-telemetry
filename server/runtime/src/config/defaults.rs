//! Server runtime defaults. This is the only place these numbers are defined.

/// Default listen address for the server process.
pub const DEFAULT_BIND: &str = "127.0.0.1:3001";
/// Local-only ticket secret used when `LIVE_TICKET_SECRET` is unset.
pub const DEFAULT_LOCAL_TICKET_SECRET: &str = "local-dev-ticket-secret";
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
