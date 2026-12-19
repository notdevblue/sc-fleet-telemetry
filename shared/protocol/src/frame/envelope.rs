//! Fixed 24-byte little-endian envelope header.

use super::channel::Channel;
use super::flags::Flags;
use super::kind::MessageKind;
use shared_types::SlotId;

/// `'S'`, `'L'`.
pub const MAGIC: [u8; 2] = [0x53, 0x4C];
/// Wire protocol version.
pub const PROTOCOL_VERSION: u8 = 1;
/// Fixed header size in bytes.
pub const HEADER_LEN: usize = 24;
/// Byte offset of the CRC32C field inside the fixed header.
pub const CRC_OFFSET: usize = 20;

/// Maximum control-plane payload accepted by the server.
pub const MAX_CONTROL_PAYLOAD: u32 = 4 * 1024;
/// Maximum summary payload accepted by the server.
pub const MAX_SUMMARY_PAYLOAD: u32 = 2 * 1024;
/// Maximum event payload accepted by the server.
pub const MAX_EVENT_PAYLOAD: u32 = 1024;
/// Maximum detail payload accepted by the server.
pub const MAX_DETAIL_PAYLOAD: u32 = 16 * 1024;
/// Maximum room snapshot payload accepted by the server.
pub const MAX_SNAPSHOT_PAYLOAD: u32 = 256 * 1024;

/// Parsed 24-byte envelope header. Payload bytes follow the optional extension header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnvelopeHeader {
    pub magic: [u8; 2],
    pub ver: u8,
    pub kind: u8,
    pub channel: u8,
    pub flags: Flags,
    pub header_len: u16,
    pub member_slot: SlotId,
    pub seq: u32,
    pub payload_len: u32,
    pub crc32c: u32,
}

/// One WebSocket binary message: header, optional extension, opaque payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    pub header: EnvelopeHeader,
    pub ext_header: Vec<u8>,
    pub payload: Vec<u8>,
}

impl EnvelopeHeader {
    pub const fn new(kind: MessageKind, channel: Channel) -> Self {
        Self {
            magic: MAGIC,
            ver: PROTOCOL_VERSION,
            kind: kind.as_u8(),
            channel: channel.as_u8(),
            flags: Flags::empty(),
            header_len: 0,
            member_slot: SlotId::UNASSIGNED,
            seq: 0,
            payload_len: 0,
            crc32c: 0,
        }
    }

    pub fn kind(self) -> Option<MessageKind> {
        MessageKind::from_u8(self.kind)
    }

    pub fn channel(self) -> Option<Channel> {
        Channel::from_u8(self.channel)
    }

    pub fn has_valid_magic_and_version(self) -> bool {
        self.magic == MAGIC && self.ver == PROTOCOL_VERSION
    }
}

impl Envelope {
    pub fn new(header: EnvelopeHeader, payload: Vec<u8>) -> Self {
        Self {
            header,
            ext_header: Vec::new(),
            payload,
        }
    }

    /// Build a frame with default magic/version. CRC is filled at encode time.
    pub fn from_parts(
        kind: MessageKind,
        channel: Channel,
        member_slot: SlotId,
        seq: u32,
        flags: Flags,
        payload: Vec<u8>,
    ) -> Self {
        let mut header = EnvelopeHeader::new(kind, channel);
        header.member_slot = member_slot;
        header.seq = seq;
        header.flags = flags;
        header.payload_len = payload.len() as u32;
        Self::new(header, payload)
    }
}
