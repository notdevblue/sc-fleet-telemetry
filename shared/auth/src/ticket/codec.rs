//! Compact binary serialization of ticket claims. HMAC is applied separately.

use super::claims::{TicketClaims, MAX_TICKET_FIELD_LEN};
use super::role::TicketRole;
use shared_error::{Error, Result};
use shared_types::RoomId;

/// Encode claims as length-prefixed little-endian bytes. Does not append a MAC.
pub fn encode_claims(claims: &TicketClaims) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    out.push(claims.v);
    write_str(&mut out, &claims.mid)?;
    write_str(&mut out, claims.oid.as_str())?;
    write_str(&mut out, claims.role.as_str())?;
    out.push(u8::from(claims.cmd));
    write_str(&mut out, &claims.cs)?;
    out.extend_from_slice(&claims.iat.to_le_bytes());
    out.extend_from_slice(&claims.exp.to_le_bytes());
    write_str(&mut out, &claims.jti)?;
    write_str(&mut out, &claims.sch)?;
    Ok(out)
}

/// Decode claims from payload bytes. Does not check signature or expiry.
pub fn decode_claims(bytes: &[u8]) -> Result<TicketClaims> {
    let mut offset = 0;
    let v = *bytes
        .get(offset)
        .ok_or_else(|| Error::auth("malformed ticket"))?;
    offset += 1;
    let mid = read_str(bytes, &mut offset)?;
    let oid = RoomId::new(read_str(bytes, &mut offset)?);
    let role = TicketRole::parse(&read_str(bytes, &mut offset)?)
        .ok_or_else(|| Error::auth("malformed ticket"))?;
    let cmd = match *bytes
        .get(offset)
        .ok_or_else(|| Error::auth("malformed ticket"))?
    {
        0 => false,
        1 => true,
        _ => return Err(Error::auth("malformed ticket")),
    };
    offset += 1;
    let cs = read_str(bytes, &mut offset)?;
    let iat = read_u64(bytes, &mut offset)?;
    let exp = read_u64(bytes, &mut offset)?;
    let jti = read_str(bytes, &mut offset)?;
    let sch = read_str(bytes, &mut offset)?;
    if offset != bytes.len() {
        return Err(Error::auth("malformed ticket"));
    }
    Ok(TicketClaims {
        v,
        mid,
        oid,
        role,
        cmd,
        cs,
        iat,
        exp,
        jti,
        sch,
    })
}

fn write_str(out: &mut Vec<u8>, value: &str) -> Result<()> {
    if value.len() > MAX_TICKET_FIELD_LEN {
        return Err(Error::limit("ticket field too long"));
    }
    out.extend_from_slice(&(value.len() as u16).to_le_bytes());
    out.extend_from_slice(value.as_bytes());
    Ok(())
}

fn read_str(bytes: &[u8], offset: &mut usize) -> Result<String> {
    let len = read_u16(bytes, offset)? as usize;
    if len > MAX_TICKET_FIELD_LEN {
        return Err(Error::limit("ticket field too long"));
    }
    let end = offset
        .checked_add(len)
        .ok_or_else(|| Error::auth("malformed ticket"))?;
    let slice = bytes
        .get(*offset..end)
        .ok_or_else(|| Error::auth("malformed ticket"))?;
    *offset = end;
    String::from_utf8(slice.to_vec()).map_err(|_| Error::auth("malformed ticket"))
}

fn read_u16(bytes: &[u8], offset: &mut usize) -> Result<u16> {
    let end = offset
        .checked_add(2)
        .ok_or_else(|| Error::auth("malformed ticket"))?;
    let slice = bytes
        .get(*offset..end)
        .ok_or_else(|| Error::auth("malformed ticket"))?;
    *offset = end;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u64(bytes: &[u8], offset: &mut usize) -> Result<u64> {
    let end = offset
        .checked_add(8)
        .ok_or_else(|| Error::auth("malformed ticket"))?;
    let slice = bytes
        .get(*offset..end)
        .ok_or_else(|| Error::auth("malformed ticket"))?;
    *offset = end;
    let mut buf = [0u8; 8];
    buf.copy_from_slice(slice);
    Ok(u64::from_le_bytes(buf))
}
