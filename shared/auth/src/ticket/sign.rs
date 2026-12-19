//! Sign ticket claims with HMAC-SHA256. Token layout is `payload || mac`.

use super::claims::{TicketClaims, TICKET_MAC_LEN};
use super::codec::encode_claims;
use super::mac::mac_bytes;
use super::verify::TicketError;

/// Sign claims with HMAC-SHA256. The returned bytes are `payload || mac`.
pub fn sign_ticket(secret: &[u8], claims: &TicketClaims) -> Result<Vec<u8>, TicketError> {
    let payload = encode_claims(claims)?;
    let mac = mac_bytes(secret, &payload)?;
    let mut token = payload;
    token.reserve(TICKET_MAC_LEN);
    token.extend_from_slice(&mac);
    Ok(token)
}
