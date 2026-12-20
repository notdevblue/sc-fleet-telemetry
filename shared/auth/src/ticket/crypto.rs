//! HMAC-SHA256 sign/verify, unix clock, and the ticket verification contract.
//! Comparison is constant-time. Token bytes are not logged.

use std::time::{SystemTime, UNIX_EPOCH};

use super::claims::{TicketClaims, TICKET_MAC_LEN, TICKET_VERSION};
use super::codec::{decode_claims, encode_claims};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use shared_error::{Error, Result};

type HmacSha256 = Hmac<Sha256>;

/// Unix seconds used when a caller does not inject `now_unix` into [`verify_ticket`].
pub fn unix_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

/// Compute HMAC-SHA256(`secret`, `payload`).
pub fn mac_bytes(secret: &[u8], payload: &[u8]) -> Result<[u8; TICKET_MAC_LEN]> {
    let mut hmac =
        HmacSha256::new_from_slice(secret).map_err(|_| Error::auth("invalid ticket secret"))?;
    hmac.update(payload);
    let result = hmac.finalize().into_bytes();
    let mut mac = [0u8; TICKET_MAC_LEN];
    mac.copy_from_slice(&result);
    Ok(mac)
}

/// Constant-time check of HMAC-SHA256(`secret`, `payload`) against `mac`.
pub fn mac_matches(secret: &[u8], payload: &[u8], mac: &[u8]) -> Result<()> {
    let mut hmac =
        HmacSha256::new_from_slice(secret).map_err(|_| Error::auth("invalid ticket secret"))?;
    hmac.update(payload);
    hmac.verify_slice(mac)
        .map_err(|_| Error::auth("ticket signature mismatch"))
}

/// Sign claims with HMAC-SHA256. The returned bytes are `payload || mac`.
pub fn sign_ticket(secret: &[u8], claims: &TicketClaims) -> Result<Vec<u8>> {
    let payload = encode_claims(claims)?;
    let mac = mac_bytes(secret, &payload)?;
    let mut token = payload;
    token.reserve(TICKET_MAC_LEN);
    token.extend_from_slice(&mac);
    Ok(token)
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
