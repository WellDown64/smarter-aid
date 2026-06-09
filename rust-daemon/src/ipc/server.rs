use std::path::Path;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{broadcast, mpsc};

use super::protocol::{HeartbeatMessage, IncomingMessage, parse_incoming};

pub struct IpcServer {
    listener: UnixListener,
    incoming_tx: mpsc::Sender<IncomingMessage>,
    outgoing_tx: broadcast::Sender<String>,
}

impl IpcServer {
    pub fn new(
        socket_path: &Path,
    ) -> anyhow::Result<(
        Self,
        mpsc::Receiver<IncomingMessage>,
        broadcast::Sender<String>,
    )> {
        if socket_path.exists() {
            std::fs::remove_file(socket_path)?;
        }
        let listener = UnixListener::bind(socket_path)?;
        let (incoming_tx, incoming_rx) = mpsc::channel(32);
        let (outgoing_tx, _outgoing_rx) = broadcast::channel(32);

        let server = IpcServer {
            listener,
            incoming_tx,
            outgoing_tx: outgoing_tx.clone(),
        };

        Ok((server, incoming_rx, outgoing_tx))
    }

    pub async fn accept_loop(&mut self) -> anyhow::Result<()> {
        loop {
            let (stream, _) = self.listener.accept().await?;
            let incoming_tx = self.incoming_tx.clone();
            let outgoing_rx = self.outgoing_tx.subscribe();

            tokio::spawn(handle_connection(stream, incoming_tx, outgoing_rx));
        }
    }
}

async fn handle_connection(
    stream: UnixStream,
    incoming_tx: mpsc::Sender<IncomingMessage>,
    outgoing_rx: broadcast::Receiver<String>,
) {
    let (reader, mut writer) = stream.into_split();
    let mut reader = BufReader::new(reader);

    // Send initial heartbeat
    let hb = HeartbeatMessage {
        msg_type: "heartbeat".into(),
    };
    let _ = writer
        .write_all((serde_json::to_string(&hb).unwrap() + "\n").as_bytes())
        .await;

    // Use a CancellationToken to signal the writer when the read loop exits
    let cancel = tokio_util::sync::CancellationToken::new();
    let writer_cancel = cancel.clone();

    // Spawn writer task to forward outgoing messages
    tokio::spawn(async move {
        let mut rx = outgoing_rx;
        loop {
            tokio::select! {
                _ = writer_cancel.cancelled() => break,
                result = rx.recv() => match result {
                    Ok(msg) => {
                        if writer.write_all((msg + "\n").as_bytes()).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        log::warn!("Writer lagged by {} messages, resuming", n);
                        continue;
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                },
            }
        }
    });

    // Read loop
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line).await {
            Ok(0) => break,
            Ok(_) => {
                if let Ok(msg) = parse_incoming(line.trim()) {
                    let _ = incoming_tx.send(msg).await;
                }
            }
            Err(_) => break,
        }
    }

    // Signal writer to stop when read loop exits
    cancel.cancel();
}

/// Test-only helper: starts the server without consuming incoming messages.
/// Callers that need to process messages should use `IpcServer::new()` directly.
pub async fn run(socket_path: &Path) -> anyhow::Result<()> {
    let (mut server, _incoming_rx, _outgoing_tx) = IpcServer::new(socket_path)?;
    server.accept_loop().await
}
