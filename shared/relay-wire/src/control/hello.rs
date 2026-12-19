//! Connection hello and reauth payloads.

use crate::identity::RoomId;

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
}

/// Hello payload. The relay interprets this message only.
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
