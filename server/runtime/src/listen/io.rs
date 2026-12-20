//! WebSocket binary read and write. Ping, pong, close, and idle reads live only here.

use std::net::TcpStream;

use shared_error::{Error, Result};
use tungstenite::{Error as WsError, Message, WebSocket};

pub type LiveSocket = WebSocket<TcpStream>;

/// One poll of the live socket after control frames are handled.
pub enum SocketRead {
    Binary(Vec<u8>),
    Idle,
    Closed,
}

pub fn read_socket(ws: &mut LiveSocket) -> Result<SocketRead> {
    loop {
        match ws.read() {
            Ok(Message::Binary(bytes)) => return Ok(SocketRead::Binary(bytes)),
            Ok(Message::Ping(payload)) => {
                ws.send(Message::Pong(payload))
                    .map_err(|err| Error::transport("pong").with_source(err))?;
            }
            Ok(Message::Close(_)) => return Ok(SocketRead::Closed),
            Ok(_) => {}
            Err(err) if is_idle_read(&err) => return Ok(SocketRead::Idle),
            Err(WsError::ConnectionClosed) | Err(WsError::AlreadyClosed) => {
                return Ok(SocketRead::Closed);
            }
            Err(WsError::Io(io))
                if matches!(
                    io.kind(),
                    std::io::ErrorKind::ConnectionReset
                        | std::io::ErrorKind::BrokenPipe
                        | std::io::ErrorKind::UnexpectedEof
                ) =>
            {
                return Ok(SocketRead::Closed);
            }
            Err(WsError::Protocol(_)) => return Ok(SocketRead::Closed),
            Err(err) => return Err(Error::transport("read").with_source(err)),
        }
    }
}

pub fn read_binary(ws: &mut LiveSocket) -> Result<Vec<u8>> {
    loop {
        match read_socket(ws)? {
            SocketRead::Binary(bytes) => return Ok(bytes),
            SocketRead::Closed => return Err(Error::disconnected("closed before hello")),
            SocketRead::Idle => return Err(Error::timeout("hello read timed out")),
        }
    }
}

pub fn send_binary(ws: &mut LiveSocket, bytes: &[u8]) -> Result<()> {
    ws.send(Message::Binary(bytes.to_vec()))
        .map_err(|err| Error::transport("send").with_source(err))
}

pub fn close_socket(ws: &mut LiveSocket) {
    let _ = ws.close(None);
}

fn is_idle_read(err: &WsError) -> bool {
    matches!(
        err,
        WsError::Io(io)
            if io.kind() == std::io::ErrorKind::WouldBlock
                || io.kind() == std::io::ErrorKind::TimedOut
    )
}
