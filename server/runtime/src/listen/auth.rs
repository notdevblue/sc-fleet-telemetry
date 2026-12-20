//! Ticket role checks and Hello claim matching. Secrets are not logged.

use shared_auth::{TicketClaims, TicketRole};
use shared_error::{Error, Result};
use shared_protocol::{ClientKind, HelloPayload};

pub fn role_allows(role: TicketRole, kind: ClientKind) -> bool {
    matches!(
        (role, kind),
        (TicketRole::Pub, ClientKind::Publisher)
            | (TicketRole::Sub, ClientKind::Viewer)
            | (TicketRole::Both, _)
    )
}

pub fn hello_matches_ticket(hello: &HelloPayload, claims: &TicketClaims) -> Result<()> {
    if claims.oid != hello.room_id {
        return Err(Error::auth("ticket room does not match Hello"));
    }
    if claims.sch != hello.schema_tag {
        return Err(Error::auth("ticket schema does not match Hello"));
    }
    if !role_allows(claims.role, hello.client_kind) {
        return Err(Error::auth("ticket role does not allow this client kind"));
    }
    Ok(())
}

pub fn can_publish(kind: ClientKind) -> bool {
    kind == ClientKind::Publisher
}
