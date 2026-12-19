//! Full envelope encode/decode: 24-byte header, optional extension, payload, CRC32C.

use super::envelope::{EnvelopeHeader, HEADER_LEN, MAX_SNAPSHOT_PAYLOAD};
use super::flags::Flags;
use shared_types::SlotId;

/// Failures while reading or writing a wire envelope. Payload meaning is never inspected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    Truncated,
    InvalidMagic,
    UnsupportedVersion,
    HeaderLenMismatch,
    PayloadTooLarge,
    CrcMismatch,
}

/// One WebSocket binary message: header plus opaque payload bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Envelope {
    pub header: EnvelopeHeader,
    pub payload: Vec<u8>,
}

impl Envelope {
    pub fn new(header: EnvelopeHeader, payload: Vec<u8>) -> Self {
        Self { header, payload }
    }

    /// Build a frame with default magic/version and a computed CRC.
    pub fn from_parts(
        kind: super::kind::MessageKind,
        channel: super::channel::Channel,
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
        Self { header, payload }
    }

    /// Encode header + payload and fill `payload_len` / `crc32c`.
    pub fn encode(&self) -> Result<Vec<u8>, FrameError> {
        if self.payload.len() as u32 > MAX_SNAPSHOT_PAYLOAD {
            return Err(FrameError::PayloadTooLarge);
        }
        if self.header.header_len != 0 {
            return Err(FrameError::HeaderLenMismatch);
        }

        let mut header = self.header;
        header.payload_len = self.payload.len() as u32;
        header.crc32c = 0;
        let mut bytes = Vec::with_capacity(HEADER_LEN + self.payload.len());
        bytes.extend_from_slice(&header.encode());
        bytes.extend_from_slice(&self.payload);
        let crc = crc32c_over_frame(&bytes);
        bytes[20..24].copy_from_slice(&crc.to_le_bytes());
        Ok(bytes)
    }

    /// Decode one envelope and check magic, version, lengths, and CRC.
    pub fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        let header = EnvelopeHeader::decode(bytes).ok_or(FrameError::Truncated)?;
        if header.magic != super::envelope::MAGIC {
            return Err(FrameError::InvalidMagic);
        }
        if header.ver != super::envelope::PROTOCOL_VERSION {
            return Err(FrameError::UnsupportedVersion);
        }
        if header.payload_len > MAX_SNAPSHOT_PAYLOAD {
            return Err(FrameError::PayloadTooLarge);
        }

        let ext_len = header.header_len as usize;
        let payload_len = header.payload_len as usize;
        let total = HEADER_LEN
            .checked_add(ext_len)
            .and_then(|n| n.checked_add(payload_len))
            .ok_or(FrameError::Truncated)?;
        if bytes.len() < total {
            return Err(FrameError::Truncated);
        }
        if bytes.len() != total {
            return Err(FrameError::HeaderLenMismatch);
        }

        let expected = crc32c_over_frame(&bytes[..total]);
        if expected != header.crc32c {
            return Err(FrameError::CrcMismatch);
        }

        let payload_start = HEADER_LEN + ext_len;
        Ok(Self {
            header,
            payload: bytes[payload_start..total].to_vec(),
        })
    }
}

/// CRC32C over header bytes except the CRC field, then extension + payload.
fn crc32c_over_frame(bytes: &[u8]) -> u32 {
    let mut crc = crc32c::crc32c(&bytes[..20]);
    if bytes.len() > HEADER_LEN {
        crc = crc32c::crc32c_append(crc, &bytes[HEADER_LEN..]);
    }
    crc
}
