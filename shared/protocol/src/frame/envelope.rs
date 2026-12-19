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

    /// Encode the header as 24 little-endian bytes.
    pub fn encode(self) -> [u8; HEADER_LEN] {
        let mut out = [0u8; HEADER_LEN];
        out[0] = self.magic[0];
        out[1] = self.magic[1];
        out[2] = self.ver;
        out[3] = self.kind;
        out[4] = self.channel;
        out[5] = self.flags.bits();
        out[6..8].copy_from_slice(&self.header_len.to_le_bytes());
        out[8..12].copy_from_slice(&self.member_slot.raw().to_le_bytes());
        out[12..16].copy_from_slice(&self.seq.to_le_bytes());
        out[16..20].copy_from_slice(&self.payload_len.to_le_bytes());
        out[20..24].copy_from_slice(&self.crc32c.to_le_bytes());
        out
    }

    /// Decode a 24-byte header. Does not validate magic, version, or CRC.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < HEADER_LEN {
            return None;
        }
        Some(Self {
            magic: [bytes[0], bytes[1]],
            ver: bytes[2],
            kind: bytes[3],
            channel: bytes[4],
            flags: Flags::from_bits(bytes[5]),
            header_len: u16::from_le_bytes([bytes[6], bytes[7]]),
            member_slot: SlotId::from_raw(u32::from_le_bytes([
                bytes[8], bytes[9], bytes[10], bytes[11],
            ])),
            seq: u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]),
            payload_len: u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]),
            crc32c: u32::from_le_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]),
        })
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
