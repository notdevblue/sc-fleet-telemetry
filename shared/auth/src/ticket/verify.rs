//! Ticket verification contract and HMAC-SHA256 implementation.

use super::claims::TicketClaims;
use super::codec::verify_ticket;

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
