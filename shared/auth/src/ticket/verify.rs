//! Ticket verification contract. Crypto and parsing land in a later phase.

use super::claims::TicketClaims;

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
