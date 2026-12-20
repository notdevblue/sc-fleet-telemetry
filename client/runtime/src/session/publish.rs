//! Collect one source sample and publish it on the live session.

use client_core::{uplink_bytes, SessionState, TelemetrySource};

use super::error::SessionError;
use super::io::send_binary;
use super::socket::ClientSocket;

pub fn publish_next(
    ws: &mut ClientSocket,
    state: &mut SessionState,
    source: &mut dyn TelemetrySource,
) -> Result<Vec<u8>, SessionError> {
    let sample = source
        .next_sample()
        .map_err(|_| SessionError::Protocol("source".into()))?;
    let seq = state.next_seq();
    let bytes = uplink_bytes(state.slot, seq, &sample)
        .map_err(|_| SessionError::Protocol("uplink".into()))?;
    send_binary(ws, &bytes)?;
    Ok(sample.payload)
}
