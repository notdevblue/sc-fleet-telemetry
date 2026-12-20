//! Ticket role checks and Hello claim matching. Secrets are not logged.

use shared_auth::{TicketClaims, TicketRole};
use shared_protocol::{ClientKind, HelloPayload};

use super::error::ListenError;

pub fn role_allows(role: TicketRole, kind: ClientKind) -> bool {
    matches!(
        (role, kind),
        (TicketRole::Pub, ClientKind::Publisher)
            | (TicketRole::Sub, ClientKind::Viewer)
            | (TicketRole::Both, _)
    )
}

pub fn hello_matches_ticket(
    hello: &HelloPayload,
    claims: &TicketClaims,
) -> Result<(), ListenError> {
    if claims.oid != hello.room_id {
        return Err(ListenError::TicketRoomMismatch);
    }
    if claims.sch != hello.schema_tag {
        return Err(ListenError::TicketSchemaMismatch);
    }
    if !role_allows(claims.role, hello.client_kind) {
        return Err(ListenError::TicketRoleDenied);
    }
    Ok(())
}

pub fn can_publish(kind: ClientKind) -> bool {
    kind == ClientKind::Publisher
}
