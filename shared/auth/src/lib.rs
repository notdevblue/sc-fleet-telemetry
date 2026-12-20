//! Shared session-ticket contract for the server and client foundations.
//!
//! Ticket version, TTL, claims, roles, and HMAC-SHA256 sign/verify are
//! defined only here. Room identifiers come from `shared-types`. Failures
//! use `shared-error`.
//!
//! Internal layout:
//! - `ticket`: claims, roles, compact codec, HMAC sign/verify

#![forbid(unsafe_code)]

pub mod ticket;

pub use ticket::{
    decode_claims, encode_claims, sign_ticket, verify_ticket, HmacTicketVerifier, TicketClaims,
    TicketRole, TicketVerifier, MAX_TICKET_FIELD_LEN, TICKET_MAC_LEN, TICKET_TTL_SECS,
    TICKET_VERSION,
};
