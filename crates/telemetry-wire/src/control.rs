//! Control-plane message stubs. Encoding is left for a later phase.

/// Who opened the socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ClientKind {
    Agent = 1,
    Web = 2,
}

impl ClientKind {
    pub const fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Agent),
            2 => Some(Self::Web),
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
    pub agent_version: String,
    pub operation_id: String,
}

/// Reauth payload sent on the same socket about every 45 seconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReauthPayload {
    pub ticket: Vec<u8>,
}

/// Viewer asks to drill into one member slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailSubscribe {
    pub member_slot: u32,
}

/// Viewer leaves drill-down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailUnsubscribe {
    pub member_slot: u32,
}

/// Relay tells an agent to start or stop the detail stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailDemand {
    pub enabled: bool,
}

/// Immediate membership revoke from the auth server on the internal-only port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kick {
    pub oid: String,
    pub mid: String,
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
    Error { code: ErrorCode },
    Presence { member_slot: u32, state: PresenceState },
}
