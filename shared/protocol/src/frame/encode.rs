//! Encode a 24-byte header and a full envelope, filling length and CRC32C.

use super::crc::crc32c_over_frame;
use super::envelope::{Envelope, EnvelopeHeader, CRC_OFFSET, HEADER_LEN};
use super::limits::max_payload_for;
use shared_error::{Error, Result};

/// Encode the fixed header as 24 little-endian bytes.
pub fn encode_header(header: EnvelopeHeader) -> [u8; HEADER_LEN] {
    let mut out = [0u8; HEADER_LEN];
    out[0] = header.magic[0];
    out[1] = header.magic[1];
    out[2] = header.ver;
    out[3] = header.kind;
    out[4] = header.channel;
    out[5] = header.flags.bits();
    out[6..8].copy_from_slice(&header.header_len.to_le_bytes());
    out[8..12].copy_from_slice(&header.member_slot.to_le_bytes());
    out[12..16].copy_from_slice(&header.seq.to_le_bytes());
    out[16..20].copy_from_slice(&header.payload_len.to_le_bytes());
    out[20..24].copy_from_slice(&header.crc32c.to_le_bytes());
    out
}

/// Encode header + extension + payload and fill `payload_len` / `crc32c`.
pub fn encode_envelope(envelope: &Envelope) -> Result<Vec<u8>> {
    let kind = envelope
        .header
        .kind()
        .ok_or_else(|| Error::protocol("unknown message kind"))?;
    if envelope.header.channel().is_none() {
        return Err(Error::protocol("unknown channel"));
    }
    if envelope.ext_header.len() != envelope.header.header_len as usize {
        return Err(Error::protocol("envelope header length mismatch"));
    }
    if envelope.payload.len() as u32 > max_payload_for(kind) {
        return Err(Error::limit("payload too large"));
    }

    let mut header = envelope.header;
    header.payload_len = envelope.payload.len() as u32;
    header.crc32c = 0;

    let mut bytes =
        Vec::with_capacity(HEADER_LEN + envelope.ext_header.len() + envelope.payload.len());
    bytes.extend_from_slice(&encode_header(header));
    bytes.extend_from_slice(&envelope.ext_header);
    bytes.extend_from_slice(&envelope.payload);

    let crc = crc32c_over_frame(&bytes, HEADER_LEN);
    bytes[CRC_OFFSET..HEADER_LEN].copy_from_slice(&crc.to_le_bytes());
    Ok(bytes)
}
