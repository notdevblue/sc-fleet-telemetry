//! Binary WebSocket read and write helpers for the client session.

use std::time::Duration;

use tungstenite::{Error as WsError, Message};

use super::error::SessionError;
use super::socket::ClientSocket;

pub fn set_read_timeout(ws: &ClientSocket, timeout: Duration) -> Result<(), SessionError> {
    ws.get_ref()
        .set_read_timeout(Some(timeout))
        .map_err(|err| SessionError::Io(err.to_string()))
}

pub fn send_binary(ws: &mut ClientSocket, bytes: &[u8]) -> Result<(), SessionError> {
    ws.send(Message::Binary(bytes.to_vec()))
        .map_err(|err| SessionError::Io(err.to_string()))
}

pub fn read_binary(ws: &mut ClientSocket) -> Result<Vec<u8>, SessionError> {
    loop {
        match ws.read() {
            Ok(Message::Binary(bytes)) => return Ok(bytes),
            Ok(Message::Ping(payload)) => {
                ws.send(Message::Pong(payload))
                    .map_err(|err| SessionError::Io(err.to_string()))?;
            }
            Ok(Message::Close(_)) => return Err(SessionError::Closed),
            Ok(_) => {}
            Err(err) if is_idle_read(&err) => return Err(SessionError::Timeout),
            Err(WsError::ConnectionClosed) | Err(WsError::AlreadyClosed) => {
                return Err(SessionError::Closed);
            }
            Err(err) => return Err(SessionError::Io(err.to_string())),
        }
    }
}

pub fn is_idle_read(err: &WsError) -> bool {
    matches!(
        err,
        WsError::Io(io)
            if io.kind() == std::io::ErrorKind::WouldBlock
                || io.kind() == std::io::ErrorKind::TimedOut
    )
}
