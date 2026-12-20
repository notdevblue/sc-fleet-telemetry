//! Start the server listener on the demo bind and wait until it is ready.

use std::sync::atomic::AtomicBool;
use std::sync::mpsc;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use server_runtime::{serve_with_ready, ServerConfig};

use crate::config::DEMO_READY_WAIT_MS;

pub struct DemoServer {
    pub endpoint: String,
    shutdown: Arc<AtomicBool>,
    worker: JoinHandle<Result<(), String>>,
}

pub fn start_server(config: ServerConfig) -> Result<DemoServer, String> {
    let shutdown = Arc::new(AtomicBool::new(false));
    let (ready_tx, ready_rx) = mpsc::channel();
    let worker_shutdown = Arc::clone(&shutdown);
    let worker = thread::spawn(move || serve_with_ready(config, worker_shutdown, Some(ready_tx)));
    let addr = ready_rx
        .recv_timeout(Duration::from_millis(DEMO_READY_WAIT_MS))
        .map_err(|err| format!("server ready: {err}"))?;
    Ok(DemoServer {
        endpoint: addr.to_string(),
        shutdown,
        worker,
    })
}

impl DemoServer {
    pub fn stop(self) -> Result<(), String> {
        self.shutdown
            .store(true, std::sync::atomic::Ordering::SeqCst);
        self.worker
            .join()
            .map_err(|_| "server thread panicked".to_string())?
    }
}
