//! Ticket verification contract and HMAC-SHA256 implementation.

use super::claims::{TicketClaims, TICKET_MAC_LEN, TICKET_VERSION};
use super::codec::decode_claims;
use super::mac::mac_matches;

/// Ticket verification failures. Implementations must not include token bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TicketError {
    Malformed,
    BadSignature,
    Expired,
    UnsupportedVersion,
    SchemaMismatch,
}

/// HMAC-SHA256 ticket verify contract.
pub trait TicketVerifier {
    fn verify(
        &self,
        token: &[u8],
        now_unix: u64,
        expected_schema: &str,
    ) -> Result<TicketClaims, TicketError>;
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
    mac_matches(secret, payload, mac)?;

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
    fn verify(
        &self,
        token: &[u8],
        now_unix: u64,
        expected_schema: &str,
    ) -> Result<TicketClaims, TicketError> {
        verify_ticket(&self.secret, token, now_unix, expected_schema)
    }
}
