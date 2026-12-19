//! Little-endian primitive writers for control payloads.

use crate::control::ControlError;

/// Maximum length-prefixed field accepted on the control plane.
pub(crate) const MAX_CONTROL_FIELD_LEN: usize = 4096;

pub(crate) fn write_u8(out: &mut Vec<u8>, value: u8) {
    out.push(value);
}

pub(crate) fn write_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

pub(crate) fn write_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

pub(crate) fn write_bytes(out: &mut Vec<u8>, bytes: &[u8]) -> Result<(), ControlError> {
    if bytes.len() > MAX_CONTROL_FIELD_LEN {
        return Err(ControlError::TooLong);
    }
    write_u16(out, bytes.len() as u16);
    out.extend_from_slice(bytes);
    Ok(())
}

pub(crate) fn write_str(out: &mut Vec<u8>, value: &str) -> Result<(), ControlError> {
    write_bytes(out, value.as_bytes())
}
