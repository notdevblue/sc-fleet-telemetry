//! Short-lived HMAC-SHA256 ticket claims.
//!
//! The server never talks to a session store. It verifies signature, expiry,
//! and these claims only. Ticket bytes and secrets must not be logged.
//! The `sch` claim is an opaque schema identifier supplied by the issuer.

use super::role::TicketRole;
use shared_types::RoomId;

/// Ticket format version.
pub const TICKET_VERSION: u8 = 1;
/// Ticket lifetime used only at connect / reauth time.
pub const TICKET_TTL_SECS: u32 = 60;
/// HMAC-SHA256 tag length in bytes.
pub const TICKET_MAC_LEN: usize = 32;
/// Maximum length-prefixed claim field.
pub const MAX_TICKET_FIELD_LEN: usize = 1024;

/// Claims the external auth server signs with HMAC-SHA256.
///
/// Recommended compact payload fields:
/// `v`, `mid`, `oid`, `role`, `cmd`, `cs`, `iat`, `exp`, `jti`, `sch`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketClaims {
    /// Ticket version (`v`).
    pub v: u8,
    /// Member id (`mid`). Opaque to the server.
    pub mid: String,
    /// Room id (`oid`).
    pub oid: RoomId,
    /// `pub` / `sub` / `both`.
    pub role: TicketRole,
    /// Whether the holder has elevated room privilege (`cmd`).
    pub cmd: bool,
    /// Display name shown in room metadata (`cs`).
    pub cs: String,
    /// Issued-at unix seconds (`iat`).
    pub iat: u64,
    /// Expiry unix seconds (`exp`).
    pub exp: u64,
    /// Near-single-use nonce (`jti`). Server keeps a short in-memory replay window.
    pub jti: String,
    /// Opaque allowed schema identifier (`sch`).
    pub sch: String,
}
