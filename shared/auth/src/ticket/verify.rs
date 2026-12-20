//! Ticket verification contract and HMAC-SHA256 implementation.

use std::time::{SystemTime, UNIX_EPOCH};

use super::claims::{TicketClaims, TICKET_MAC_LEN, TICKET_VERSION};
use super::codec::decode_claims;
use super::mac::mac_matches;
use shared_error::{Error, Result};

/// Unix seconds used when a caller does not inject `now_unix` into [`verify_ticket`].
pub fn unix_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

/// HMAC-SHA256 ticket verify contract.
pub trait TicketVerifier {
    fn verify(&self, token: &[u8], now_unix: u64, expected_schema: &str) -> Result<TicketClaims>;
}

/// Verify signature, version, expiry, and schema. Token bytes are not logged.
pub fn verify_ticket(
    secret: &[u8],
    token: &[u8],
    now_unix: u64,
    expected_schema: &str,
) -> Result<TicketClaims> {
    if token.len() <= TICKET_MAC_LEN {
        return Err(Error::auth("malformed ticket"));
    }
    let (payload, mac) = token.split_at(token.len() - TICKET_MAC_LEN);
    mac_matches(secret, payload, mac)?;

    let claims = decode_claims(payload)?;
    if claims.v != TICKET_VERSION {
        return Err(Error::auth("unsupported ticket version"));
    }
    if now_unix >= claims.exp {
        return Err(Error::auth("ticket expired"));
    }
    if claims.sch != expected_schema {
        return Err(Error::auth("ticket schema mismatch"));
    }
    Ok(claims)
}

/// Local HMAC-SHA256 verifier. The secret never leaves this type.
#[derive(Clone)]
pub struct HmacTicketVerifier {
    secret: Vec<u8>,
}

impl HmacTicketVerifier {
    pub fn new(secret: impl AsRef<[u8]>) -> Self {
        Self {
            secret: secret.as_ref().to_vec(),
        }
    }
}

impl TicketVerifier for HmacTicketVerifier {
    fn verify(&self, token: &[u8], now_unix: u64, expected_schema: &str) -> Result<TicketClaims> {
        verify_ticket(&self.secret, token, now_unix, expected_schema)
    }
}
