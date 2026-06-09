use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use tempfile::tempdir;

#[test]
fn test_server_sends_heartbeat() {
    let dir = tempdir().unwrap();
    let socket_path = dir.path().join("test.sock");

    let path = socket_path.clone();
    // Spawn server in background thread (infinite accept loop, so don't join)
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            smarteraidd::ipc::server::run(&path).await.unwrap();
        });
    });

    std::thread::sleep(Duration::from_millis(200));

    let mut stream = UnixStream::connect(&socket_path).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    // Read heartbeat message
    let mut buf = [0u8; 4096];
    let n = stream.read(&mut buf).unwrap();
    let msg: serde_json::Value = serde_json::from_slice(&buf[..n]).unwrap();
    assert_eq!(msg["type"], "heartbeat");
}

#[test]
fn test_server_receives_display_message() {
    let dir = tempdir().unwrap();
    let socket_path = dir.path().join("test2.sock");

    let path = socket_path.clone();
    // Spawn server in background thread (infinite accept loop, so don't join)
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            smarteraidd::ipc::server::run(&path).await.unwrap();
        });
    });

    std::thread::sleep(Duration::from_millis(200));

    let mut stream = UnixStream::connect(&socket_path).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();

    // Read initial heartbeat
    let mut buf = [0u8; 4096];
    let n = stream.read(&mut buf).unwrap();
    assert!(n > 0, "expected heartbeat data");

    // Send display message (flat JSON with type discriminator)
    let json = r#"{"type":"display","suggestions":[{"id":"1","text":"test","priority":1,"level":"info"}]}"#;
    stream
        .write_all((json.to_string() + "\n").as_bytes())
        .unwrap();

    // Give server time to process the message, then drop
    std::thread::sleep(Duration::from_millis(100));
}
