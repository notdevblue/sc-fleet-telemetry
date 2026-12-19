//! Shared session-ticket contract for the server and client foundations.
//!
//! Ticket version, TTL, claims, roles, and the HMAC-SHA256 verify trait are
//! defined only here. Room identifiers come from `shared-types`.
//!
//! Internal layout:
//! - `ticket`: claims, roles, verify contract

#![forbid(unsafe_code)]

pub mod ticket;

pub use ticket::{
    TicketClaims, TicketError, TicketRole, TicketVerifier, TICKET_TTL_SECS, TICKET_VERSION,
};
