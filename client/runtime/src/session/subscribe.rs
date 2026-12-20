//! Wait for a room broadcast whose payload matches the published sample.

use std::time::{Duration, Instant};

use client_core::{decode_frame, FrameSink};
use shared_protocol::MessageKind;

use crate::config::{DEFAULT_READ_TIMEOUT_MS, DEFAULT_SUBSCRIBE_WAIT_MS};

use super::error::SessionError;
use super::io::{read_binary, set_read_timeout};
use super::socket::ClientSocket;

pub fn wait_for_payload(
    ws: &mut ClientSocket,
    expected: &[u8],
    sink: &mut dyn FrameSink,
) -> Result<(), SessionError> {
    set_read_timeout(ws, Duration::from_millis(DEFAULT_READ_TIMEOUT_MS))?;
    let deadline = Instant::now() + Duration::from_millis(DEFAULT_SUBSCRIBE_WAIT_MS);
    while Instant::now() < deadline {
        match read_binary(ws) {
            Ok(bytes) => {
                if accept_if_match(&bytes, expected, sink)? {
                    return Ok(());
                }
            }
            Err(SessionError::Timeout) => {}
            Err(err) => return Err(err),
        }
    }
    Err(SessionError::Timeout)
}

fn accept_if_match(
    bytes: &[u8],
    expected: &[u8],
    sink: &mut dyn FrameSink,
) -> Result<bool, SessionError> {
    let envelope = decode_frame(bytes).map_err(|_| SessionError::Protocol("downlink".into()))?;
    let matched =
        envelope.header.kind() == Some(MessageKind::PubSummary) && envelope.payload == expected;
    sink.accept(envelope)
        .map_err(|_| SessionError::Protocol("sink".into()))?;
    Ok(matched)
}
