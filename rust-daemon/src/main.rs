mod config;
mod capture;
mod overlay;
mod ipc;

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use capture::screenshot;
use capture::input::InputCollector;
use overlay::layer_shell::Hud;
use ipc::protocol::{CaptureMessage, WindowInfo, IncomingMessage};
use config::DaemonConfig;

use tokio::sync::Mutex;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();

    let config_path = std::env::var("SMARTERAID_CONFIG")
        .unwrap_or_else(|_| "~/.config/smarteraidd/daemon.toml".into());
    let config_path = shellexpand::tilde(&config_path).into_owned();

    let config = if Path::new(&config_path).exists() {
        DaemonConfig::from_file(&config_path)?
    } else {
        log::info!("No config file at {}, using defaults", config_path);
        DaemonConfig::default()
    };

    let socket_path = Path::new(&config.socket_path);
    let interval_secs = config.capture_interval_sec;

    // Start IPC server (channels: incoming=IncomingMessage, outgoing=String)
    let (mut ipc_server, incoming_tx, outgoing_rx) =
        ipc::server::IpcServer::new(socket_path)?;
    let outgoing_rx = Arc::new(Mutex::new(outgoing_rx));

    // Initialize capture
    let input_collector = Arc::new(InputCollector::new()?);

    // Initialize HUD with Wayland rendering
    let hud = Arc::new(Hud::new(&config));

    // Background IPC accept loop
    tokio::spawn(async move {
        if let Err(e) = ipc_server.accept_loop().await {
            log::error!("IPC accept loop error: {}", e);
        }
    });

    // Shared pause state — clone for the handler task
    let paused = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let paused_fwd = paused.clone();

    // Background: forward incoming messages to HUD and update pause state
    let hud_fwd = hud.clone();
    let mut incoming_rx = incoming_tx;
    tokio::spawn(async move {
        while let Some(msg) = incoming_rx.recv().await {
            match msg {
                IncomingMessage::Display(d) => {
                    let texts: Vec<(String, String)> = d
                        .suggestions
                        .iter()
                        .map(|s| (s.id.clone(), s.text.clone()))
                        .collect();
                    hud_fwd.update_suggestions(texts);
                }
                IncomingMessage::Pause(p) => {
                    paused_fwd.store(p.paused, Ordering::SeqCst);
                    if p.paused {
                        hud_fwd.show_pause_indicator();
                    } else {
                        hud_fwd.clear();
                    }
                }
            }
        }
    });

    // Graceful shutdown on Ctrl-C
    let shutdown = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let shutdown_flag = shutdown.clone();
    let hud_shutdown = hud.clone();
    tokio::spawn(async move {
        tokio::signal::ctrl_c().await.ok();
        log::info!("Ctrl-C received, shutting down...");
        shutdown_flag.store(true, Ordering::Relaxed);
        hud_shutdown.shutdown();
    });

    // Main capture loop
    while !shutdown.load(Ordering::Relaxed) {
        if !paused.load(Ordering::Relaxed) {
            let screenshot_b64 = match screenshot::capture().await {
                Ok(data) => data,
                Err(e) => {
                    log::error!("Screenshot failed: {}", e);
                    tokio::time::sleep(Duration::from_secs(interval_secs)).await;
                    continue;
                }
            };

            let _ = input_collector.poll();
            let events = input_collector.drain_events();

            let capture = CaptureMessage {
                msg_type: "capture".into(),
                timestamp: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs_f64(),
                screenshot: screenshot_b64,
                events,
                window: WindowInfo {
                    title: String::new(),
                    app_class: String::new(),
                },
            };

            let tx = outgoing_rx.lock().await;
            let _ = tx.send(capture.to_json());
        }

        tokio::time::sleep(Duration::from_secs(interval_secs)).await;
    }
    Ok(())
}
