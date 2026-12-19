//! HMAC-SHA256 over ticket payload bytes. Comparison is constant-time.

use super::claims::TICKET_MAC_LEN;
use super::verify::TicketError;
use hmac::{Hmac, Mac};
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

/// Compute HMAC-SHA256(`secret`, `payload`).
pub fn mac_bytes(secret: &[u8], payload: &[u8]) -> Result<[u8; TICKET_MAC_LEN], TicketError> {
    let mut hmac = HmacSha256::new_from_slice(secret).map_err(|_| TicketError::BadSignature)?;
    hmac.update(payload);
    let result = hmac.finalize().into_bytes();
    let mut mac = [0u8; TICKET_MAC_LEN];
    mac.copy_from_slice(&result);
    Ok(mac)
}

/// Constant-time check of HMAC-SHA256(`secret`, `payload`) against `mac`.
pub fn mac_matches(secret: &[u8], payload: &[u8], mac: &[u8]) -> Result<(), TicketError> {
    let mut hmac = HmacSha256::new_from_slice(secret).map_err(|_| TicketError::BadSignature)?;
    hmac.update(payload);
    hmac.verify_slice(mac)
        .map_err(|_| TicketError::BadSignature)
}
