//! Compact binary ticket: length-prefixed claims followed by HMAC-SHA256.

use super::claims::{TicketClaims, TICKET_VERSION};
use super::role::TicketRole;
use super::verify::TicketError;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use shared_types::RoomId;

type HmacSha256 = Hmac<Sha256>;

/// HMAC-SHA256 tag length in bytes.
pub const TICKET_MAC_LEN: usize = 32;

const MAX_FIELD_LEN: usize = 1024;

/// Sign claims with HMAC-SHA256. The returned bytes are `payload || mac`.
pub fn sign_ticket(secret: &[u8], claims: &TicketClaims) -> Result<Vec<u8>, TicketError> {
    let payload = encode_claims(claims)?;
    let mac = mac_bytes(secret, &payload)?;
    let mut token = payload;
    token.extend_from_slice(&mac);
    Ok(token)
}

/// Verify signature, version, expiry, and schema. Token bytes are not logged.
pub fn verify_ticket(
    secret: &[u8],
    token: &[u8],
    now_unix: u64,
    expected_schema: &str,
) -> Result<TicketClaims, TicketError> {
    if token.len() <= TICKET_MAC_LEN {
        return Err(TicketError::Malformed);
    }
    let (payload, mac) = token.split_at(token.len() - TICKET_MAC_LEN);
    let mut hmac = HmacSha256::new_from_slice(secret).map_err(|_| TicketError::BadSignature)?;
    hmac.update(payload);
    hmac.verify_slice(mac)
        .map_err(|_| TicketError::BadSignature)?;

    let claims = decode_claims(payload)?;
    if claims.v != TICKET_VERSION {
        return Err(TicketError::UnsupportedVersion);
    }
    if now_unix >= claims.exp {
        return Err(TicketError::Expired);
    }
    if claims.sch != expected_schema {
        return Err(TicketError::SchemaMismatch);
    }
    Ok(claims)
}

fn mac_bytes(secret: &[u8], payload: &[u8]) -> Result<[u8; TICKET_MAC_LEN], TicketError> {
    let mut hmac = HmacSha256::new_from_slice(secret).map_err(|_| TicketError::BadSignature)?;
    hmac.update(payload);
    let result = hmac.finalize().into_bytes();
    let mut mac = [0u8; TICKET_MAC_LEN];
    mac.copy_from_slice(&result);
    Ok(mac)
}

fn encode_claims(claims: &TicketClaims) -> Result<Vec<u8>, TicketError> {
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

fn decode_claims(bytes: &[u8]) -> Result<TicketClaims, TicketError> {
    let mut offset = 0;
    let v = *bytes.get(offset).ok_or(TicketError::Malformed)?;
    offset += 1;
    let mid = read_str(bytes, &mut offset)?;
    let oid = RoomId::new(read_str(bytes, &mut offset)?);
    let role = TicketRole::parse(&read_str(bytes, &mut offset)?).ok_or(TicketError::Malformed)?;
    let cmd = match *bytes.get(offset).ok_or(TicketError::Malformed)? {
        0 => false,
        1 => true,
        _ => return Err(TicketError::Malformed),
    };
    offset += 1;
    let cs = read_str(bytes, &mut offset)?;
    let iat = read_u64(bytes, &mut offset)?;
    let exp = read_u64(bytes, &mut offset)?;
    let jti = read_str(bytes, &mut offset)?;
    let sch = read_str(bytes, &mut offset)?;
    if offset != bytes.len() {
        return Err(TicketError::Malformed);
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

fn write_str(out: &mut Vec<u8>, value: &str) -> Result<(), TicketError> {
    if value.len() > MAX_FIELD_LEN {
        return Err(TicketError::Malformed);
    }
    out.extend_from_slice(&(value.len() as u16).to_le_bytes());
    out.extend_from_slice(value.as_bytes());
    Ok(())
}

fn read_str(bytes: &[u8], offset: &mut usize) -> Result<String, TicketError> {
    let len = read_u16(bytes, offset)? as usize;
    if len > MAX_FIELD_LEN {
        return Err(TicketError::Malformed);
    }
    let end = offset.checked_add(len).ok_or(TicketError::Malformed)?;
    let slice = bytes.get(*offset..end).ok_or(TicketError::Malformed)?;
    *offset = end;
    String::from_utf8(slice.to_vec()).map_err(|_| TicketError::Malformed)
}

fn read_u16(bytes: &[u8], offset: &mut usize) -> Result<u16, TicketError> {
    let end = offset.checked_add(2).ok_or(TicketError::Malformed)?;
    let slice = bytes.get(*offset..end).ok_or(TicketError::Malformed)?;
    *offset = end;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u64(bytes: &[u8], offset: &mut usize) -> Result<u64, TicketError> {
    let end = offset.checked_add(8).ok_or(TicketError::Malformed)?;
    let slice = bytes.get(*offset..end).ok_or(TicketError::Malformed)?;
    *offset = end;
    let mut buf = [0u8; 8];
    buf.copy_from_slice(slice);
    Ok(u64::from_le_bytes(buf))
}
