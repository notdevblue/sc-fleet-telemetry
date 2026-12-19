//! Ticket claims, roles, and the HMAC-SHA256 verify contract.

mod claims;
mod role;
mod verify;

pub use claims::{TicketClaims, TICKET_TTL_SECS, TICKET_VERSION};
pub use role::TicketRole;
pub use verify::{TicketError, TicketVerifier};
