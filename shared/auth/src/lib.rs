//! Shared session-ticket contract for the server and client foundations.
//!
//! Ticket version, TTL, claims, roles, and HMAC-SHA256 sign/verify are
//! defined only here. Room identifiers come from `shared-types`.
//!
//! Internal layout:
//! - `ticket`: claims, roles, compact codec, verify contract

#![forbid(unsafe_code)]

pub mod ticket;

pub use ticket::{
    sign_ticket, verify_ticket, HmacTicketVerifier, TicketClaims, TicketError, TicketRole,
    TicketVerifier, TICKET_MAC_LEN, TICKET_TTL_SECS, TICKET_VERSION,
};
