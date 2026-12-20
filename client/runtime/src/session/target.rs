//! Connection target and Hello identity for one live session.

use shared_protocol::ClientKind;
use shared_types::RoomId;

/// Inputs required to open a publisher or viewer session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionTarget {
    pub endpoint: String,
    pub ticket: Vec<u8>,
    pub client_kind: ClientKind,
    pub schema_tag: String,
    pub client_version: String,
    pub room_id: RoomId,
}
