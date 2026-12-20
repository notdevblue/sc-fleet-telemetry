//! One connected publisher or viewer session.

use client_core::{SessionState, TelemetrySource};

use super::close::close;
use super::connect::connect;
use super::drain::drain_snapshot;
use super::error::SessionError;
use super::hello::handshake;
use super::publish::publish_next;
use super::sink::CollectingSink;
use super::socket::ClientSocket;
use super::subscribe::wait_for_payload;
use super::target::SessionTarget;

/// Live WebSocket session after TCP connect.
pub struct LiveSession {
    ws: ClientSocket,
    pub state: SessionState,
    pub sink: CollectingSink,
}

impl LiveSession {
    pub fn open(target: &SessionTarget) -> Result<Self, SessionError> {
        let mut ws = connect(target)?;
        let mut state = SessionState::new();
        handshake(&mut ws, target, &mut state)?;
        let mut sink = CollectingSink::new();
        drain_snapshot(&mut ws, &mut state, &mut sink)?;
        Ok(Self { ws, state, sink })
    }

    pub fn publish(&mut self, source: &mut dyn TelemetrySource) -> Result<Vec<u8>, SessionError> {
        publish_next(&mut self.ws, &mut self.state, source)
    }

    pub fn wait_for_payload(&mut self, expected: &[u8]) -> Result<(), SessionError> {
        wait_for_payload(&mut self.ws, expected, &mut self.sink)
    }

    pub fn drain(&mut self) -> Result<(), SessionError> {
        drain_snapshot(&mut self.ws, &mut self.state, &mut self.sink)
    }

    pub fn close(mut self) -> Result<(), SessionError> {
        close(&mut self.ws, &mut self.state)
    }
}
