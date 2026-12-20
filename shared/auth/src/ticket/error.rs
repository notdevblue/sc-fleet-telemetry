//! Ticket verification failures. Token bytes are never included.

/// Ticket verification failures. Implementations must not include token bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TicketError {
    #[error("malformed ticket")]
    Malformed,
    #[error("bad ticket signature")]
    BadSignature,
    #[error("ticket expired")]
    Expired,
    #[error("unsupported ticket version")]
    UnsupportedVersion,
    #[error("ticket schema mismatch")]
    SchemaMismatch,
}
