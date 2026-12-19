//! Short-lived HMAC-SHA256 ticket claims issued by an external auth server.
//!
//! The relay never talks to a session store. It verifies signature, expiry,
//! and these claims only. Ticket bytes and secrets must not be logged.

/// Ticket format version.
pub const TICKET_VERSION: u8 = 1;
/// Ticket lifetime used only at connect / reauth time.
pub const TICKET_TTL_SECS: u32 = 60;

/// Publisher / subscriber role carried in claim `role`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TicketRole {
    /// Agent uplink.
    Pub,
    /// Browser viewer.
    Sub,
    /// Browser preview of the caller's own uplink.
    Both,
}

impl TicketRole {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pub => "pub",
            Self::Sub => "sub",
            Self::Both => "both",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pub" => Some(Self::Pub),
            "sub" => Some(Self::Sub),
            "both" => Some(Self::Both),
            _ => None,
        }
    }
}

/// Claims the external auth server signs with HMAC-SHA256.
///
/// Recommended compact payload fields:
/// `v`, `mid`, `oid`, `role`, `cmd`, `cs`, `iat`, `exp`, `jti`, `sch`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TicketClaims {
    /// Ticket version (`v`).
    pub v: u8,
    /// Member id (`mid`). Opaque to the relay.
    pub mid: String,
    /// Operation / room id (`oid`).
    pub oid: String,
    /// `pub` / `sub` / `both`.
    pub role: TicketRole,
    /// Whether the holder is the operation commander (`cmd`).
    pub cmd: bool,
    /// Callsign shown in room metadata (`cs`).
    pub cs: String,
    /// Issued-at unix seconds (`iat`).
    pub iat: u64,
    /// Expiry unix seconds (`exp`). TTL is 60 seconds.
    pub exp: u64,
    /// Near-single-use nonce (`jti`). Relay keeps a short in-memory replay window.
    pub jti: String,
    /// Allowed schema package (`sch`), e.g. `sc.game.telemetry.v1`.
    pub sch: String,
}

impl TicketClaims {
    pub fn schema_allowed(&self) -> bool {
        self.sch == crate::SCHEMA_PACKAGE
    }
}
