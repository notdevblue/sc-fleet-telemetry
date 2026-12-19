//! Little-endian primitive reader for control payloads.

use super::write::MAX_CONTROL_FIELD_LEN;
use crate::control::ControlError;

pub(crate) struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    pub(crate) fn finish(self) -> Result<(), ControlError> {
        if self.offset == self.bytes.len() {
            Ok(())
        } else {
            Err(ControlError::TrailingBytes)
        }
    }

    pub(crate) fn read_u8(&mut self) -> Result<u8, ControlError> {
        let value = *self.bytes.get(self.offset).ok_or(ControlError::Truncated)?;
        self.offset += 1;
        Ok(value)
    }

    pub(crate) fn read_u16(&mut self) -> Result<u16, ControlError> {
        let slice = self.take(2)?;
        Ok(u16::from_le_bytes([slice[0], slice[1]]))
    }

    pub(crate) fn read_u32(&mut self) -> Result<u32, ControlError> {
        let slice = self.take(4)?;
        Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    pub(crate) fn read_bytes(&mut self) -> Result<Vec<u8>, ControlError> {
        let len = self.read_u16()? as usize;
        if len > MAX_CONTROL_FIELD_LEN {
            return Err(ControlError::TooLong);
        }
        Ok(self.take(len)?.to_vec())
    }

    pub(crate) fn read_str(&mut self) -> Result<String, ControlError> {
        String::from_utf8(self.read_bytes()?).map_err(|_| ControlError::InvalidValue)
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], ControlError> {
        let end = self
            .offset
            .checked_add(len)
            .ok_or(ControlError::Truncated)?;
        let slice = self
            .bytes
            .get(self.offset..end)
            .ok_or(ControlError::Truncated)?;
        self.offset = end;
        Ok(slice)
    }
}
