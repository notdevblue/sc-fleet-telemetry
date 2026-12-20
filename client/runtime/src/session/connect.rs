//! Open a TCP WebSocket to the live endpoint.

use std::net::TcpStream;

use tungstenite::client::client;

use super::error::SessionError;
use super::socket::ClientSocket;
use super::target::SessionTarget;

pub fn connect(target: &SessionTarget) -> Result<ClientSocket, SessionError> {
    let stream = TcpStream::connect(&target.endpoint)
        .map_err(|err| SessionError::Connect(err.to_string()))?;
    stream
        .set_nodelay(true)
        .map_err(|err| SessionError::Connect(err.to_string()))?;
    let url = format!("ws://{}/live", target.endpoint);
    let (ws, _) = client(url, stream).map_err(|err| SessionError::Handshake(err.to_string()))?;
    Ok(ws)
}
