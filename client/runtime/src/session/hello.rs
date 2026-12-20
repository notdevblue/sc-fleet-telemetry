//! Send Hello with a ticket and wait for the assigned slot.

use std::time::Duration;

use client_core::{decode_frame, hello_bytes, SessionState};
use shared_protocol::HelloPayload;
use shared_types::SlotId;

use crate::config::DEFAULT_READ_TIMEOUT_MS;

use super::error::SessionError;
use super::io::{read_binary, send_binary, set_read_timeout};
use super::socket::ClientSocket;
use super::target::SessionTarget;

pub fn handshake(
    ws: &mut ClientSocket,
    target: &SessionTarget,
    state: &mut SessionState,
) -> Result<(), SessionError> {
    state.begin_handshake();
    let payload = HelloPayload {
        ticket: target.ticket.clone(),
        client_kind: target.client_kind,
        schema_tag: target.schema_tag.clone(),
        client_version: target.client_version.clone(),
        room_id: target.room_id.clone(),
    };
    let bytes =
        hello_bytes(payload, state.seq).map_err(|_| SessionError::Protocol("hello".into()))?;
    send_binary(ws, &bytes)?;
    set_read_timeout(ws, Duration::from_millis(DEFAULT_READ_TIMEOUT_MS))?;
    wait_for_slot(ws, state)
}

fn wait_for_slot(ws: &mut ClientSocket, state: &mut SessionState) -> Result<(), SessionError> {
    loop {
        let bytes = read_binary(ws)?;
        let envelope =
            decode_frame(&bytes).map_err(|_| SessionError::Protocol("downlink".into()))?;
        if envelope.header.member_slot != SlotId::UNASSIGNED {
            state.mark_live(envelope.header.member_slot);
            return Ok(());
        }
    }
}
