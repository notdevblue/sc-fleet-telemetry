//! Close a live WebSocket session.

use client_core::SessionState;

use super::error::SessionError;
use super::socket::ClientSocket;

pub fn close(ws: &mut ClientSocket, state: &mut SessionState) -> Result<(), SessionError> {
    state.close();
    ws.close(None)
        .map_err(|err| SessionError::Io(err.to_string()))
}
