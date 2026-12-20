//! Issue local demo tickets with the shared-auth signer.

use shared_auth::{sign_ticket, TicketClaims, TicketRole, TICKET_TTL_SECS, TICKET_VERSION};
use shared_types::RoomId;

use super::clock::unix_now;
use crate::config::DEMO_TICKET_SECRET;

pub fn issue_ticket(
    mid: &str,
    callsign: &str,
    role: TicketRole,
    room_id: &str,
    schema_tag: &str,
    jti: &str,
) -> Result<Vec<u8>, String> {
    let now = unix_now();
    let claims = TicketClaims {
        v: TICKET_VERSION,
        mid: mid.to_string(),
        oid: RoomId::new(room_id),
        role,
        cmd: false,
        cs: callsign.to_string(),
        iat: now,
        exp: now.saturating_add(u64::from(TICKET_TTL_SECS)),
        jti: jti.to_string(),
        sch: schema_tag.to_string(),
    };
    sign_ticket(DEMO_TICKET_SECRET.as_bytes(), &claims).map_err(|err| format!("ticket: {err:?}"))
}
