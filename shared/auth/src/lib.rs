//! Shared session-ticket contract for the server and client foundations.
//!
//! Ticket version, TTL, claims, roles, HMAC-SHA256 sign/verify, and the
//! unix clock used for expiry checks are defined only here. Room identifiers
//! come from `shared-types`. Failures use `shared-error`. `verify_ticket`
//! still takes an injected `now_unix`.
//!
//! Internal layout:
//! - `ticket`: claims, roles, compact codec, HMAC sign/verify

#![forbid(unsafe_code)]

pub mod ticket;

pub use ticket::{
    decode_claims, encode_claims, sign_ticket, unix_now_secs, verify_ticket, HmacTicketVerifier,
    TicketClaims, TicketRole, TicketVerifier, MAX_TICKET_FIELD_LEN, TICKET_MAC_LEN,
    TICKET_TTL_SECS, TICKET_VERSION,
};
