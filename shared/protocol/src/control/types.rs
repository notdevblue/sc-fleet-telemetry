//! Control-plane message types: hello, reauth, demand, session, and summary.

use shared_types::{PresenceState, RoomId, SlotId};

/// Who opened the socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ClientKind {
    Publisher = 1,
    Viewer = 2,
}

impl ClientKind {
    pub const fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Publisher),
            2 => Some(Self::Viewer),
            _ => None,
        }
    }

    pub const fn as_u8(self) -> u8 {
        self as u8
    }
}

/// Hello payload. The server interprets this message only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelloPayload {
    pub ticket: Vec<u8>,
    pub client_kind: ClientKind,
    pub schema_tag: String,
    pub client_version: String,
    pub room_id: RoomId,
}

/// Reauth payload sent on the same socket at the configured interval.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReauthPayload {
    pub ticket: Vec<u8>,
}

/// Viewer asks to drill into one member slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailSubscribe {
    pub member_slot: SlotId,
}

/// Viewer leaves drill-down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailUnsubscribe {
    pub member_slot: SlotId,
}

/// Server tells a publisher to start or stop the detail stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailDemand {
    pub enabled: bool,
}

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

/// Summary payload stays opaque. Encode/decode copies the bytes unchanged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryPayload {
    pub bytes: Vec<u8>,
}

impl SummaryPayload {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }

    pub fn encode(&self) -> Vec<u8> {
        self.bytes.clone()
    }

    pub fn decode(bytes: &[u8]) -> Self {
        Self {
            bytes: bytes.to_vec(),
        }
    }
}

/// Tagged control message used by later codec work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControlMessage {
    Hello(HelloPayload),
    Reauth(ReauthPayload),
    Heartbeat,
    DetailSubscribe(DetailSubscribe),
    DetailUnsubscribe(DetailUnsubscribe),
    DetailDemand(DetailDemand),
    Kick(Kick),
    Error {
        code: ErrorCode,
    },
    Presence {
        member_slot: SlotId,
        state: PresenceState,
    },
}
