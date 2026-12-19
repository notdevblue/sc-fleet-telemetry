//! Ticket claims, roles, HMAC-SHA256 sign/verify, and the verify contract.

mod claims;
mod codec;
mod role;
mod verify;

pub use claims::{TicketClaims, TICKET_TTL_SECS, TICKET_VERSION};
pub use codec::{sign_ticket, verify_ticket, TICKET_MAC_LEN};
pub use role::TicketRole;
pub use verify::{HmacTicketVerifier, TicketError, TicketVerifier};
