//! Room engine contract and runtime limits. Numeric defaults are owned by the
//! server runtime config. Payload ceilings stay in `shared-protocol`.

use crate::membership::Room;
use shared_error::Result;
use shared_types::RoomId;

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
}

/// Room engine contract used by the server composition root.
pub trait ServerEngine {
    fn limits(&self) -> EngineLimits;
    fn create_room(&mut self, id: RoomId) -> Result<()>;
    fn room(&self, id: &RoomId) -> Option<&Room>;
}
