//! Compact binary codecs for Hello, Presence, and Summary payloads.

use super::hello::{ClientKind, HelloPayload};
use shared_types::{PresenceState, RoomId, SlotId};

/// Codec failures. Token bytes are never included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodecError {
    Truncated,
    InvalidValue,
    TooLong,
}

const MAX_FIELD_LEN: usize = 4096;

/// Presence payload: slot + state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PresencePayload {
    pub member_slot: SlotId,
    pub state: PresenceState,
}

/// Summary payload stays opaque bytes. The server copies them as-is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryPayload {
    pub bytes: Vec<u8>,
}

impl HelloPayload {
    pub fn encode(&self) -> Result<Vec<u8>, CodecError> {
        let mut out = Vec::new();
        write_bytes(&mut out, &self.ticket)?;
        out.push(self.client_kind as u8);
        write_str(&mut out, &self.schema_tag)?;
        write_str(&mut out, &self.client_version)?;
        write_str(&mut out, self.room_id.as_str())?;
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, CodecError> {
        let mut offset = 0;
        let ticket = read_bytes(bytes, &mut offset)?;
        let kind = *bytes.get(offset).ok_or(CodecError::Truncated)?;
        offset += 1;
        let client_kind = ClientKind::from_u8(kind).ok_or(CodecError::InvalidValue)?;
        let schema_tag = read_str(bytes, &mut offset)?;
        let client_version = read_str(bytes, &mut offset)?;
        let room_id = RoomId::new(read_str(bytes, &mut offset)?);
        if offset != bytes.len() {
            return Err(CodecError::InvalidValue);
        }
        Ok(Self {
            ticket,
            client_kind,
            schema_tag,
            client_version,
            room_id,
        })
    }
}

impl PresencePayload {
    pub fn encode(self) -> Vec<u8> {
        let mut out = Vec::with_capacity(5);
        out.extend_from_slice(&self.member_slot.raw().to_le_bytes());
        out.push(self.state.as_u8());
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, CodecError> {
        if bytes.len() != 5 {
            return Err(CodecError::Truncated);
        }
        let member_slot =
            SlotId::from_raw(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
        let state = PresenceState::from_u8(bytes[4]).ok_or(CodecError::InvalidValue)?;
        Ok(Self { member_slot, state })
    }
}

impl SummaryPayload {
    pub fn encode(&self) -> Vec<u8> {
        self.bytes.clone()
    }

    pub fn decode(bytes: &[u8]) -> Self {
        Self {
            bytes: bytes.to_vec(),
        }
    }

    /// Best-effort UTF-8 preview for local console output.
    pub fn preview(&self) -> String {
        String::from_utf8_lossy(&self.bytes).into_owned()
    }
}

impl ClientKind {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }
}

fn write_bytes(out: &mut Vec<u8>, bytes: &[u8]) -> Result<(), CodecError> {
    if bytes.len() > MAX_FIELD_LEN {
        return Err(CodecError::TooLong);
    }
    out.extend_from_slice(&(bytes.len() as u16).to_le_bytes());
    out.extend_from_slice(bytes);
    Ok(())
}

fn write_str(out: &mut Vec<u8>, value: &str) -> Result<(), CodecError> {
    write_bytes(out, value.as_bytes())
}

fn read_bytes(bytes: &[u8], offset: &mut usize) -> Result<Vec<u8>, CodecError> {
    let len = read_u16(bytes, offset)? as usize;
    if len > MAX_FIELD_LEN {
        return Err(CodecError::TooLong);
    }
    let end = offset.checked_add(len).ok_or(CodecError::Truncated)?;
    let slice = bytes.get(*offset..end).ok_or(CodecError::Truncated)?;
    *offset = end;
    Ok(slice.to_vec())
}

fn read_str(bytes: &[u8], offset: &mut usize) -> Result<String, CodecError> {
    let raw = read_bytes(bytes, offset)?;
    String::from_utf8(raw).map_err(|_| CodecError::InvalidValue)
}

fn read_u16(bytes: &[u8], offset: &mut usize) -> Result<u16, CodecError> {
    let end = offset.checked_add(2).ok_or(CodecError::Truncated)?;
    let slice = bytes.get(*offset..end).ok_or(CodecError::Truncated)?;
    *offset = end;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}
