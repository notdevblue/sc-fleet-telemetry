//! Build a client session target from demo identity and an issued ticket.

use client_runtime::{ClientConfig, SessionTarget};
use shared_protocol::ClientKind;
use shared_types::RoomId;

pub fn session_target(
    endpoint: &str,
    ticket: Vec<u8>,
    kind: ClientKind,
    config: &ClientConfig,
    room_id: &str,
) -> SessionTarget {
    SessionTarget {
        endpoint: endpoint.to_string(),
        ticket,
        client_kind: kind,
        schema_tag: config.schema_tag.to_string(),
        client_version: config.client_version.clone(),
        room_id: RoomId::new(room_id),
    }
}
