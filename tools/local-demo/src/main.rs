//! Start a local server, one mock publisher, and one viewer, then exit cleanly.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use client_runtime::config::ClientConfig;
use server_runtime::config::ServerConfig;

fn main() {
    if let Err(msg) = run() {
        eprintln!("local-demo: {msg}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut server_config = ServerConfig::from_env_and_cli(Some("127.0.0.1:0".to_string()), None)?;
    server_config.bind = "127.0.0.1:0".to_string();

    let shutdown = Arc::new(AtomicBool::new(false));
    let (ready_tx, ready_rx) = mpsc::channel();
    let server_shutdown = Arc::clone(&shutdown);
    let server_thread = thread::spawn(move || {
        server_runtime::serve_with_ready(server_config, server_shutdown, Some(ready_tx))
    });

    let addr = ready_rx
        .recv_timeout(Duration::from_secs(5))
        .map_err(|err| format!("server did not start: {err}"))?;
    let server = addr.to_string();
    println!("local-demo server={server}");

    let viewer_stop = Arc::new(AtomicBool::new(false));
    let publisher_stop = Arc::new(AtomicBool::new(false));

    let mut viewer = ClientConfig::from_env_and_cli(
        true,
        None,
        Some(server.clone()),
        Some("sub".to_string()),
        Some("local-demo".to_string()),
        Some("mock-sub".to_string()),
    )?;
    viewer.mock = true;

    let mut publisher = ClientConfig::from_env_and_cli(
        true,
        None,
        Some(server),
        Some("pub".to_string()),
        Some("local-demo".to_string()),
        Some("mock-pub".to_string()),
    )?;
    publisher.mock = true;

    let viewer_flag = Arc::clone(&viewer_stop);
    let viewer_thread = thread::spawn(move || client_runtime::run_live(viewer, viewer_flag));

    thread::sleep(Duration::from_millis(200));

    let publisher_flag = Arc::clone(&publisher_stop);
    let publisher_thread =
        thread::spawn(move || client_runtime::run_live(publisher, publisher_flag));

    thread::sleep(Duration::from_secs(3));

    publisher_stop.store(true, Ordering::SeqCst);
    let _ = publisher_thread.join();
    thread::sleep(Duration::from_millis(200));
    viewer_stop.store(true, Ordering::SeqCst);
    let _ = viewer_thread.join();

    shutdown.store(true, Ordering::SeqCst);
    match server_thread.join() {
        Ok(Ok(())) => {
            println!("local-demo complete");
            Ok(())
        }
        Ok(Err(msg)) => Err(msg),
        Err(_) => Err("server thread panicked".into()),
    }
}
