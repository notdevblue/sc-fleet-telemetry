//! Bind the listen address and accept WebSocket connections.

use std::io::ErrorKind;
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use shared_error::{Error, Result};

use super::hub::Hub;
use super::session::handle_connection;
use crate::config::ServerConfig;

/// Bind `config.bind` and serve until `shutdown` is set.
pub fn serve(
    config: ServerConfig,
    shutdown: Arc<AtomicBool>,
    ready: Option<Sender<std::net::SocketAddr>>,
) -> Result<()> {
    let _ = config.require_ticket_secret()?;
    let listener = TcpListener::bind(&config.bind)
        .map_err(|err| Error::io(format!("bind {}: {err}", config.bind)).with_source(err))?;
    listener.set_nonblocking(true)?;
    let local = listener.local_addr()?;
    println!("server-runtime listening on {local}");
    if let Some(ready) = ready {
        let _ = ready.send(local);
    }

    let accept_poll = config.accept_poll_interval;
    let hub = Arc::new(Hub::from_config(&config)?);
    accept_loop(listener, hub, shutdown, accept_poll)
}

fn accept_loop(
    listener: TcpListener,
    hub: Arc<Hub>,
    shutdown: Arc<AtomicBool>,
    accept_poll: Duration,
) -> Result<()> {
    let mut workers = Vec::new();
    while !shutdown.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, peer)) => {
                if let Err(err) = stream.set_nonblocking(false) {
                    eprintln!("server-runtime: accepted socket: {err}");
                    continue;
                }
                let hub = Arc::clone(&hub);
                let shutdown = Arc::clone(&shutdown);
                workers.push(thread::spawn(move || {
                    if let Err(err) = handle_connection(stream, hub, shutdown) {
                        eprintln!("server-runtime: connection {peer}: {err}");
                    }
                }));
            }
            Err(err) if err.kind() == ErrorKind::WouldBlock => {
                thread::sleep(accept_poll);
            }
            Err(err) => return Err(err.into()),
        }
        workers.retain(|worker| !worker.is_finished());
    }

    for worker in workers {
        let _ = worker.join();
    }
    println!("server-runtime stopped");
    Ok(())
}
