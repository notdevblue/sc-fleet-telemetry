//! Drain join-snapshot frames until the socket goes idle.

use std::time::Duration;

use client_core::{decode_frame, FrameSink, SessionState};
use shared_types::SlotId;

use crate::config::DEFAULT_SNAPSHOT_IDLE_MS;

use super::error::SessionError;
use super::io::{read_binary, set_read_timeout};
use super::socket::ClientSocket;

pub fn drain_snapshot(
    ws: &mut ClientSocket,
    state: &mut SessionState,
    sink: &mut dyn FrameSink,
) -> Result<(), SessionError> {
    set_read_timeout(ws, Duration::from_millis(DEFAULT_SNAPSHOT_IDLE_MS))?;
    loop {
        match read_binary(ws) {
            Ok(bytes) => accept_frame(&bytes, state, sink)?,
            Err(SessionError::Timeout) => return Ok(()),
            Err(err) => return Err(err),
        }
    }
}

fn accept_frame(
    bytes: &[u8],
    state: &mut SessionState,
    sink: &mut dyn FrameSink,
) -> Result<(), SessionError> {
    let envelope = decode_frame(bytes).map_err(|_| SessionError::Protocol("downlink".into()))?;
    if envelope.header.member_slot != SlotId::UNASSIGNED && state.slot == SlotId::UNASSIGNED {
        state.mark_live(envelope.header.member_slot);
    }
    sink.accept(envelope)
        .map_err(|_| SessionError::Protocol("sink".into()))
}
