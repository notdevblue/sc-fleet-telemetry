//! Decode a 24-byte header and a full envelope, checking magic, lengths, and CRC.

use super::crc::crc32c_over_frame;
use super::envelope::{Envelope, EnvelopeHeader, HEADER_LEN, MAGIC, PROTOCOL_VERSION};
use super::flags::Flags;
use super::limits::max_payload_for;
use shared_error::{Error, Result};
use shared_types::SlotId;

/// Decode a 24-byte header. Does not validate magic, version, or CRC.
pub fn decode_header(bytes: &[u8]) -> Result<EnvelopeHeader> {
    if bytes.len() < HEADER_LEN {
        return Err(Error::protocol("truncated envelope header"));
    }
    Ok(EnvelopeHeader {
        magic: [bytes[0], bytes[1]],
        ver: bytes[2],
        kind: bytes[3],
        channel: bytes[4],
        flags: Flags::from_bits(bytes[5]),
        header_len: u16::from_le_bytes([bytes[6], bytes[7]]),
        member_slot: SlotId::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]),
        seq: u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]),
        payload_len: u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]),
        crc32c: u32::from_le_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]),
    })
}

/// Decode one envelope and check magic, version, kind, channel, lengths, and CRC.
pub fn decode_envelope(bytes: &[u8]) -> Result<Envelope> {
    let header = decode_header(bytes)?;
    if header.magic != MAGIC {
        return Err(Error::protocol("invalid envelope magic"));
    }
    if header.ver != PROTOCOL_VERSION {
        return Err(Error::protocol("unsupported protocol version"));
    }
    let kind = header
        .kind()
        .ok_or_else(|| Error::protocol("unknown message kind"))?;
    if header.channel().is_none() {
        return Err(Error::protocol("unknown channel"));
    }
    if header.payload_len > max_payload_for(kind) {
        return Err(Error::limit("payload too large"));
    }

    let ext_len = header.header_len as usize;
    let payload_len = header.payload_len as usize;
    let total = HEADER_LEN
        .checked_add(ext_len)
        .and_then(|n| n.checked_add(payload_len))
        .ok_or_else(|| Error::protocol("truncated envelope"))?;
    if bytes.len() < total {
        return Err(Error::protocol("truncated envelope"));
    }
    if bytes.len() != total {
        return Err(Error::protocol("envelope header length mismatch"));
    }

    let expected = crc32c_over_frame(&bytes[..total], HEADER_LEN);
    if expected != header.crc32c {
        return Err(Error::protocol("envelope crc mismatch"));
    }

    let payload_start = HEADER_LEN + ext_len;
    Ok(Envelope {
        header,
        ext_header: bytes[HEADER_LEN..payload_start].to_vec(),
        payload: bytes[payload_start..total].to_vec(),
    })
}
