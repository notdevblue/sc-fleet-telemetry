//! Kick, presence, and error codes.

use crate::identity::RoomId;

/// Immediate membership revoke from the auth server on the internal-only port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kick {
    pub room_id: RoomId,
    pub member_id: String,
}

/// Slot presence advertised to viewers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PresenceState {
    Live = 1,
    Stale = 2,
    Disconnected = 3,
    Left = 4,
}

/// Relay error / close reasons. Payload contents are never included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum ErrorCode {
    HelloTimeout = 1,
    InvalidTicket = 2,
    TicketExpired = 3,
    SchemaMismatch = 4,
    PrivacyFlagMissing = 5,
    PayloadTooLarge = 6,
    RateLimited = 7,
    ReauthRequired = 8,
    RoomFull = 9,
    Replaced = 10,
}
