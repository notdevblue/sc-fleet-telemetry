//! Envelope header primitives: channel, kind, flags, CRC32C, and payload ceilings.

use super::envelope::{
    MAX_CONTROL_PAYLOAD, MAX_DETAIL_PAYLOAD, MAX_EVENT_PAYLOAD, MAX_SNAPSHOT_PAYLOAD,
    MAX_SUMMARY_PAYLOAD,
};

/// Logical channel inside a wire envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Channel {
    /// Control plane: hello, reauth, heartbeat, kick, demand.
    Ctrl = 0,
    /// Situation-board summary projection.
    Summary = 1,
    /// Discrete events (spawn, downed, seat, alerts).
    Event = 2,
    /// On-demand drill-down detail.
    Detail = 3,
    /// Connection hello.
    Hello = 4,
}

impl Channel {
    pub const fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Ctrl),
            1 => Some(Self::Summary),
            2 => Some(Self::Event),
            3 => Some(Self::Detail),
            4 => Some(Self::Hello),
            _ => None,
        }
    }

    pub const fn as_u8(self) -> u8 {
        self as u8
    }
}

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

/// Bit flags stored in the envelope header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Flags(u8);

impl Flags {
    pub const KEYFRAME: u8 = 1 << 0;
    pub const STALE: u8 = 1 << 1;
    pub const PRIVACY_APPLIED: u8 = 1 << 2;

    pub const fn empty() -> Self {
        Self(0)
    }

    pub const fn from_bits(bits: u8) -> Self {
        Self(bits)
    }

    pub const fn bits(self) -> u8 {
        self.0
    }

    pub const fn contains(self, mask: u8) -> bool {
        self.0 & mask == mask
    }

    pub const fn with(self, mask: u8) -> Self {
        Self(self.0 | mask)
    }

    pub const fn is_keyframe(self) -> bool {
        self.contains(Self::KEYFRAME)
    }

    pub const fn is_stale(self) -> bool {
        self.contains(Self::STALE)
    }

    pub const fn privacy_applied(self) -> bool {
        self.contains(Self::PRIVACY_APPLIED)
    }
}

/// Reflected Castagnoli polynomial.
const CRC32C_POLY: u32 = 0x82F6_3B78;

/// CRC32C over one or more byte slices, matching the wire checksum.
pub fn crc32c(parts: &[&[u8]]) -> u32 {
    let mut crc = 0xFFFF_FFFF;
    for part in parts {
        for &byte in *part {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ CRC32C_POLY
                } else {
                    crc >> 1
                };
            }
        }
    }
    !crc
}

/// CRC covers header bytes before the checksum field, then extension and payload.
pub fn crc32c_over_frame(bytes: &[u8], header_len: usize) -> u32 {
    crc32c(&[&bytes[..super::envelope::CRC_OFFSET], &bytes[header_len..]])
}

/// Maximum payload accepted for a message kind.
pub const fn max_payload_for(kind: MessageKind) -> u32 {
    match kind {
        MessageKind::Hello
        | MessageKind::Reauth
        | MessageKind::Heartbeat
        | MessageKind::DetailSubscribe
        | MessageKind::DetailUnsubscribe
        | MessageKind::DetailDemand
        | MessageKind::KickOrError
        | MessageKind::Presence => MAX_CONTROL_PAYLOAD,
        MessageKind::PubSummary => MAX_SUMMARY_PAYLOAD,
        MessageKind::PubEvent | MessageKind::RoomEvent => MAX_EVENT_PAYLOAD,
        MessageKind::PubDetail | MessageKind::PubKeyframe | MessageKind::DetailFrame => {
            MAX_DETAIL_PAYLOAD
        }
        MessageKind::RoomSnapshot | MessageKind::RoomTick => MAX_SNAPSHOT_PAYLOAD,
    }
}
