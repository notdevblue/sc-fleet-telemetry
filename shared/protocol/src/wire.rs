//! Little-endian primitive reader and writers for control payloads.

use shared_error::{Error, Result};

/// Maximum length-prefixed field accepted on the control plane.
pub(crate) const MAX_CONTROL_FIELD_LEN: usize = 4096;

pub(crate) struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    pub(crate) fn finish(self) -> Result<()> {
        if self.offset == self.bytes.len() {
            Ok(())
        } else {
            Err(Error::protocol("trailing control payload bytes"))
        }
    }

    pub(crate) fn read_u8(&mut self) -> Result<u8> {
        let value = *self
            .bytes
            .get(self.offset)
            .ok_or_else(|| Error::protocol("truncated control payload"))?;
        self.offset += 1;
        Ok(value)
    }

    pub(crate) fn read_u16(&mut self) -> Result<u16> {
        let slice = self.take(2)?;
        Ok(u16::from_le_bytes([slice[0], slice[1]]))
    }

    pub(crate) fn read_u32(&mut self) -> Result<u32> {
        let slice = self.take(4)?;
        Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    pub(crate) fn read_bytes(&mut self) -> Result<Vec<u8>> {
        let len = self.read_u16()? as usize;
        if len > MAX_CONTROL_FIELD_LEN {
            return Err(Error::limit("control field too long"));
        }
        Ok(self.take(len)?.to_vec())
    }

    pub(crate) fn read_str(&mut self) -> Result<String> {
        String::from_utf8(self.read_bytes()?).map_err(|_| Error::protocol("invalid control string"))
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8]> {
        let end = self
            .offset
            .checked_add(len)
            .ok_or_else(|| Error::protocol("truncated control payload"))?;
        let slice = self
            .bytes
            .get(self.offset..end)
            .ok_or_else(|| Error::protocol("truncated control payload"))?;
        self.offset = end;
        Ok(slice)
    }
}

pub(crate) fn write_u8(out: &mut Vec<u8>, value: u8) {
    out.push(value);
}

pub(crate) fn write_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

pub(crate) fn write_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

pub(crate) fn write_bytes(out: &mut Vec<u8>, bytes: &[u8]) -> Result<()> {
    if bytes.len() > MAX_CONTROL_FIELD_LEN {
        return Err(Error::limit("control field too long"));
    }
    write_u16(out, bytes.len() as u16);
    out.extend_from_slice(bytes);
    Ok(())
}

pub(crate) fn write_str(out: &mut Vec<u8>, value: &str) -> Result<()> {
    write_bytes(out, value.as_bytes())
}
