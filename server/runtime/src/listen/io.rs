//! WebSocket binary read and write helpers.

use std::net::TcpStream;

use tungstenite::{Error as WsError, Message, WebSocket};

use super::error::ListenError;

pub type LiveSocket = WebSocket<TcpStream>;

pub fn read_binary(ws: &mut LiveSocket) -> Result<Vec<u8>, ListenError> {
    loop {
        match ws.read() {
            Ok(Message::Binary(bytes)) => return Ok(bytes),
            Ok(Message::Ping(payload)) => {
                ws.send(Message::Pong(payload))?;
            }
            Ok(Message::Close(_)) => return Err(ListenError::ClosedBeforeHello),
            Ok(_) => {}
            Err(err) => return Err(err.into()),
        }
    }
}

pub fn send_binary(ws: &mut LiveSocket, bytes: &[u8]) -> Result<(), ListenError> {
    ws.send(Message::Binary(bytes.to_vec()))?;
    Ok(())
}

pub fn is_idle_read(err: &WsError) -> bool {
    matches!(
        err,
        WsError::Io(io)
            if io.kind() == std::io::ErrorKind::WouldBlock
                || io.kind() == std::io::ErrorKind::TimedOut
    )
}
