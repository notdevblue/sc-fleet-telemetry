//! Kick, presence messages, and error codes.

use shared_types::RoomId;

/// Immediate membership revoke from the auth server on the internal-only port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kick {
    pub room_id: RoomId,
    pub member_id: String,
}

/// Server error / close reasons. Payload contents are never included.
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

impl ErrorCode {
    pub const fn from_u16(value: u16) -> Option<Self> {
        match value {
            1 => Some(Self::HelloTimeout),
            2 => Some(Self::InvalidTicket),
            3 => Some(Self::TicketExpired),
            4 => Some(Self::SchemaMismatch),
            5 => Some(Self::PrivacyFlagMissing),
            6 => Some(Self::PayloadTooLarge),
            7 => Some(Self::RateLimited),
            8 => Some(Self::ReauthRequired),
            9 => Some(Self::RoomFull),
            10 => Some(Self::Replaced),
            _ => None,
        }
    }

    pub const fn as_u16(self) -> u16 {
        self as u16
    }
}

/// Discriminator for the shared Kick / Error envelope kind.
pub(crate) const KICK_OR_ERROR_KICK: u8 = 0;
pub(crate) const KICK_OR_ERROR_ERROR: u8 = 1;
