//! CRC32C (Castagnoli) used by the envelope checksum.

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
