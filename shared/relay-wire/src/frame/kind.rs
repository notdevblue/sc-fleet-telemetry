//! Envelope message kinds.

/// Direction-aware message kind stored in the envelope header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum MessageKind {
    Hello = 1,
    Reauth = 2,
    Heartbeat = 3,
    PubSummary = 4,
    PubEvent = 5,
    PubDetail = 6,
    PubKeyframe = 7,
    RoomSnapshot = 8,
    RoomTick = 9,
    RoomEvent = 10,
    DetailFrame = 11,
    DetailSubscribe = 12,
    DetailUnsubscribe = 13,
    DetailDemand = 14,
    KickOrError = 15,
    Presence = 16,
}

impl MessageKind {
    pub const fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Hello),
            2 => Some(Self::Reauth),
            3 => Some(Self::Heartbeat),
            4 => Some(Self::PubSummary),
            5 => Some(Self::PubEvent),
            6 => Some(Self::PubDetail),
            7 => Some(Self::PubKeyframe),
            8 => Some(Self::RoomSnapshot),
            9 => Some(Self::RoomTick),
            10 => Some(Self::RoomEvent),
            11 => Some(Self::DetailFrame),
            12 => Some(Self::DetailSubscribe),
            13 => Some(Self::DetailUnsubscribe),
            14 => Some(Self::DetailDemand),
            15 => Some(Self::KickOrError),
            16 => Some(Self::Presence),
            _ => None,
        }
    }

    pub const fn as_u8(self) -> u8 {
        self as u8
    }
}
