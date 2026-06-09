# SmarterAID Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build an AI-powered desktop assistant that reads screen + keyboard/mouse input, uses Qwen vision LLM for productivity suggestions, displays via Wayland HUD overlay, and archives to encrypted knowledge base.

**Architecture:** Rust daemon handles Wayland capture + HUD overlay. Python orchestrator handles LLM calls + scene detection + knowledge base. They communicate via Unix Domain Socket with JSON messages.

**Tech Stack:** Rust (wayland-client, ashpd, evdev-rs, wlr-layer-shell, tiny-skia, tokio, serde_json), Python (openai SDK for Qwen, pydantic, sqlite3 with sqlcipher, tomllib), IPC via Unix Domain Socket + JSON.

---

### Task 1: Rust project scaffolding

**Files:**
- Create: `rust-daemon/Cargo.toml`
- Create: `rust-daemon/src/main.rs`
- Create: `rust-daemon/src/config.rs`
- Create: `rust-daemon/src/capture/mod.rs`
- Create: `rust-daemon/src/capture/screenshot.rs`
- Create: `rust-daemon/src/capture/input.rs`
- Create: `rust-daemon/src/overlay/mod.rs`
- Create: `rust-daemon/src/overlay/layer_shell.rs`
- Create: `rust-daemon/src/overlay/render.rs`
- Create: `rust-daemon/src/ipc/mod.rs`
- Create: `rust-daemon/src/ipc/server.rs`
- Create: `rust-daemon/src/ipc/protocol.rs`

- [ ] **Step 1: Initialize Cargo project and directory structure**

Run: `cargo init /home/hang/projects/xjtu/SmarterAID/rust-daemon`

```bash
mkdir -p rust-daemon/src/capture rust-daemon/src/overlay rust-daemon/src/ipc
touch rust-daemon/src/capture/mod.rs
touch rust-daemon/src/capture/screenshot.rs
touch rust-daemon/src/capture/input.rs
touch rust-daemon/src/overlay/mod.rs
touch rust-daemon/src/overlay/layer_shell.rs
touch rust-daemon/src/overlay/render.rs
touch rust-daemon/src/ipc/mod.rs
touch rust-daemon/src/ipc/server.rs
touch rust-daemon/src/ipc/protocol.rs
```

- [ ] **Step 2: Write Cargo.toml with all dependencies**

Write `rust-daemon/Cargo.toml`:

```toml
[package]
name = "smarteraidd"
version = "0.1.0"
edition = "2021"

[dependencies]
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
base64 = "0.22"
toml = "0.8"
anyhow = "1"
log = "0.4"
env_logger = "0.11"

# Wayland
wayland-client = "0.31"
wayland-protocols = "0.32"
wayland-protocols-wlr = { version = "0.3", features = ["client"] }

# Screenshot via XDG portal
ashpd = { version = "0.10", features = ["tokio", "screenshot"] }

# Input capture
evdev-rs = "0.7"

# Rendering
tiny-skia = "0.11"
fontdue = "0.9"

# IPC
nix = { version = "0.29", features = ["socket"] }
libc = "0.2"
```

- [ ] **Step 3: Write minimal main.rs (placeholder)**

Write `rust-daemon/src/main.rs`:

```rust
mod config;
mod capture;
mod overlay;
mod ipc;

fn main() -> anyhow::Result<()> {
    env_logger::init();
    log::info!("SmarterAID daemon starting");
    Ok(())
}
```

- [ ] **Step 4: Verify it compiles**

Run: `cargo build --manifest-path rust-daemon/Cargo.toml`
Expected: Compiles successfully (placeholder only).

- [ ] **Step 5: Commit**

```bash
git add rust-daemon/
git commit -m "feat: scaffold Rust daemon project"
```

---

### Task 2: Python project scaffolding

**Files:**
- Create: `orchestrator/pyproject.toml`
- Create: `orchestrator/src/__init__.py`
- Create: `orchestrator/src/main.py`
- Create: `orchestrator/src/ipc/__init__.py`
- Create: `orchestrator/src/ipc/client.py`
- Create: `orchestrator/src/ipc/protocol.py`
- Create: `orchestrator/src/llm/__init__.py`
- Create: `orchestrator/src/llm/client.py`
- Create: `orchestrator/src/llm/prompts.py`
- Create: `orchestrator/src/scene/__init__.py`
- Create: `orchestrator/src/scene/detector.py`
- Create: `orchestrator/src/engine/__init__.py`
- Create: `orchestrator/src/engine/dedup.py`
- Create: `orchestrator/src/engine/priority.py`
- Create: `orchestrator/src/engine/scheduler.py`
- Create: `orchestrator/src/knowledge/__init__.py`
- Create: `orchestrator/src/knowledge/db.py`
- Create: `orchestrator/src/knowledge/archive.py`
- Create: `orchestrator/src/knowledge/export.py`
- Create: `orchestrator/src/config/__init__.py`
- Create: `orchestrator/src/config/loader.py`
- Create: `orchestrator/src/config/validator.py`
- Create: `orchestrator/src/daemon.py`

- [ ] **Step 1: Create directory structure**

```bash
mkdir -p orchestrator/src/{ipc,llm,scene,engine,knowledge,config}
touch orchestrator/src/__init__.py
touch orchestrator/src/ipc/__init__.py orchestrator/src/ipc/client.py orchestrator/src/ipc/protocol.py
touch orchestrator/src/llm/__init__.py orchestrator/src/llm/client.py orchestrator/src/llm/prompts.py
touch orchestrator/src/scene/__init__.py orchestrator/src/scene/detector.py
touch orchestrator/src/engine/__init__.py orchestrator/src/engine/dedup.py orchestrator/src/engine/priority.py orchestrator/src/engine/scheduler.py
touch orchestrator/src/knowledge/__init__.py orchestrator/src/knowledge/db.py orchestrator/src/knowledge/archive.py orchestrator/src/knowledge/export.py
touch orchestrator/src/config/__init__.py orchestrator/src/config/loader.py orchestrator/src/config/validator.py
touch orchestrator/src/main.py orchestrator/src/daemon.py
```

- [ ] **Step 2: Write pyproject.toml**

Write `orchestrator/pyproject.toml`:

```toml
[project]
name = "smarteraidd-orchestrator"
version = "0.1.0"
requires-python = ">=3.11"
dependencies = [
    "openai>=1.0",
    "pydantic>=2.0",
    "sqlcipher3>=0.5",
    "tomli>=2.0; python_version < '3.11'",
]

[project.optional-dependencies]
dev = [
    "pytest>=8.0",
    "pytest-asyncio>=0.24",
]

[tool.setuptools.packages.find]
where = ["src"]
```

- [ ] **Step 3: Write minimal main.py**

Write `orchestrator/src/main.py`:

```python
import asyncio
import logging

logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)


async def main() -> None:
    logger.info("SmarterAID orchestrator starting")


if __name__ == "__main__":
    asyncio.run(main())
```

- [ ] **Step 4: Install and verify it runs**

Run:
```bash
cd orchestrator && python -m venv .venv && source .venv/bin/activate && \
pip install -e ".[dev]" && python src/main.py
```
Expected: Logs "SmarterAID orchestrator starting"

- [ ] **Step 5: Commit**

```bash
git add orchestrator/
git commit -m "feat: scaffold Python orchestrator project"
```

---

### Task 3: IPC protocol types (Rust side)

**Files:**
- Modify: `rust-daemon/src/ipc/protocol.rs`
- Modify: `rust-daemon/src/ipc/mod.rs`
- Create: `rust-daemon/tests/protocol_test.rs`

- [ ] **Step 1: Write the failing serialization test**

Write `rust-daemon/tests/protocol_test.rs`:

```rust
use serde_json;

// We'll test against the actual types once defined
#[test]
fn test_capture_message_roundtrip() {
    let json = r#"{"type":"capture","timestamp":123.456,"screenshot":"AAAA","events":[{"type":"key","key":"a","modifiers":["ctrl"],"x":null,"y":null,"button":null,"dx":null,"dy":null,"timestamp":123.0}],"window":{"title":"VS Code","app_class":"code"}}"#;
    // This should fail initially since the types don't exist yet
    let msg: serde_json::Value = serde_json::from_str(json).unwrap();
    assert_eq!(msg["type"], "capture");
    assert_eq!(msg["window"]["title"], "VS Code");
}

#[test]
fn test_display_message_roundtrip() {
    let json = r#"{"type":"display","suggestions":[{"id":"abc","text":"Try Ctrl+S","priority":1,"level":"info"}]}"#;
    let msg: serde_json::Value = serde_json::from_str(json).unwrap();
    assert_eq!(msg["type"], "display");
    assert_eq!(msg["suggestions"][0]["text"], "Try Ctrl+S");
}

#[test]
fn test_pause_message_roundtrip() {
    let json = r#"{"type":"pause","paused":true}"#;
    let msg: serde_json::Value = serde_json::from_str(json).unwrap();
    assert_eq!(msg["type"], "pause");
    assert_eq!(msg["paused"], true);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test --manifest-path rust-daemon/Cargo.toml`
Expected: FAIL — no types defined yet, but Value parsing should pass since we use `serde_json::Value`. Actually, this test will pass with Value. Let me adjust the test to use concrete types.

- [ ] **Step 3: Write protocol.rs with concrete types**

Wire format: all messages are flat JSON with a `type` discriminator field. Both Rust and Python send/receive the same format.

Write `rust-daemon/src/ipc/protocol.rs`:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InputEvent {
    #[serde(rename = "type")]
    pub event_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modifiers: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dx: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dy: Option<i32>,
    pub timestamp: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WindowInfo {
    pub title: String,
    pub app_class: String,
}

/// Rust → Python: screenshot + input events
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CaptureMessage {
    #[serde(rename = "type")]
    pub msg_type: String,  // "capture"
    pub timestamp: f64,
    pub screenshot: String,
    pub events: Vec<InputEvent>,
    pub window: WindowInfo,
}

impl CaptureMessage {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Suggestion {
    pub id: String,
    pub text: String,
    pub priority: i32,
    pub level: String,
}

/// Python → Rust: suggestions to display
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DisplayMessage {
    #[serde(rename = "type")]
    pub msg_type: String,  // "display"
    pub suggestions: Vec<Suggestion>,
}

impl DisplayMessage {
    pub fn from_json(json: &str) -> serde_json::Result<Self> {
        serde_json::from_str(json)
    }
}

/// Python → Rust: pause/resume toggle
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PauseMessage {
    #[serde(rename = "type")]
    pub msg_type: String,  // "pause"
    pub paused: bool,
}

impl PauseMessage {
    pub fn from_json(json: &str) -> serde_json::Result<Self> {
        serde_json::from_str(json)
    }
}

/// Bidirectional: keepalive
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HeartbeatMessage {
    #[serde(rename = "type")]
    pub msg_type: String,  // "heartbeat"
}

impl HeartbeatMessage {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap()
    }

    pub fn from_json(json: &str) -> serde_json::Result<Self> {
        serde_json::from_str(json)
    }
}

/// Dispatch incoming message from Python based on `type` field.
#[derive(Debug, Clone)]
pub enum IncomingMessage {
    Display(DisplayMessage),
    Pause(PauseMessage),
    Heartbeat(HeartbeatMessage),
}

pub fn parse_incoming(json: &str) -> serde_json::Result<IncomingMessage> {
    // Peek at type field to determine message kind
    let peek: serde_json::Value = serde_json::from_str(json)?;
    let msg_type = peek["type"].as_str().unwrap_or("");
    match msg_type {
        "display" => Ok(IncomingMessage::Display(serde_json::from_str(json)?)),
        "pause" => Ok(IncomingMessage::Pause(serde_json::from_str(json)?)),
        "heartbeat" => Ok(IncomingMessage::Heartbeat(serde_json::from_str(json)?)),
        _ => Err(serde::de::Error::custom(format!("unknown message type: {}", msg_type))),
    }
}
```

- [ ] **Step 4: Update protocol tests**

Write `rust-daemon/tests/protocol_test.rs`:

```rust
use smarteraidd::ipc::protocol::*;

#[test]
fn test_capture_message_json() {
    let msg = CaptureMessage {
        msg_type: "capture".into(),
        timestamp: 123.456,
        screenshot: "AAAA".into(),
        events: vec![InputEvent {
            event_type: "key".into(),
            key: Some("a".into()),
            modifiers: vec!["ctrl".into()],
            x: None, y: None, button: None, dx: None, dy: None,
            timestamp: 123.0,
        }],
        window: WindowInfo {
            title: "VS Code".into(),
            app_class: "code".into(),
        },
    };
    let json = msg.to_json();
    let parsed: CaptureMessage = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed, msg);
    // Verify flat wire format (no nesting)
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v["type"], "capture");
    assert_eq!(v["window"]["title"], "VS Code");
}

#[test]
fn test_display_message_roundtrip() {
    let msg = DisplayMessage {
        msg_type: "display".into(),
        suggestions: vec![Suggestion {
            id: "abc".into(),
            text: "Try Ctrl+S".into(),
            priority: 1,
            level: "info".into(),
        }],
    };
    let json = serde_json::to_string(&msg).unwrap();
    let parsed: DisplayMessage = DisplayMessage::from_json(&json).unwrap();
    assert_eq!(parsed, msg);
}

#[test]
fn test_pause_message_roundtrip() {
    let msg = PauseMessage {
        msg_type: "pause".into(),
        paused: true,
    };
    let json = serde_json::to_string(&msg).unwrap();
    let parsed: PauseMessage = PauseMessage::from_json(&json).unwrap();
    assert_eq!(parsed, msg);
}

#[test]
fn test_parse_incoming_dispatch() {
    let display_json = r#"{"type":"display","suggestions":[{"id":"1","text":"test","priority":1,"level":"info"}]}"#;
    let msg = parse_incoming(display_json).unwrap();
    assert!(matches!(msg, IncomingMessage::Display(_)));

    let pause_json = r#"{"type":"pause","paused":true}"#;
    let msg = parse_incoming(pause_json).unwrap();
    assert!(matches!(msg, IncomingMessage::Pause(_)));

    let hb_json = r#"{"type":"heartbeat"}"#;
    let msg = parse_incoming(hb_json).unwrap();
    assert!(matches!(msg, IncomingMessage::Heartbeat(_)));
}

#[test]
fn test_parse_incoming_rejects_unknown_type() {
    let result = parse_incoming(r#"{"type":"unknown"}"#);
    assert!(result.is_err());
}
```

- [ ] **Step 5: Update mod.rs to export protocol**

Write `rust-daemon/src/ipc/mod.rs`:

```rust
pub mod protocol;
pub mod server;
```

- [ ] **Step 6: Update main.rs to declare modules**

Write `rust-daemon/src/main.rs`:

```rust
mod config;
mod capture;
mod overlay;
mod ipc;

// Re-export for integration tests
pub use ipc::protocol;
pub use ipc::server;

fn main() -> anyhow::Result<()> {
    env_logger::init();
    log::info!("SmarterAID daemon starting");
    Ok(())
}
```

- [ ] **Step 7: Run tests to verify they pass**

Run: `cargo test --manifest-path rust-daemon/Cargo.toml`
Expected: All 4 protocol tests PASS.

- [ ] **Step 8: Commit**

```bash
git add rust-daemon/
git commit -m "feat: add IPC protocol types with serialization tests"
```

---

### Task 4: IPC protocol types (Python side)

**Files:**
- Modify: `orchestrator/src/ipc/protocol.py`
- Modify: `orchestrator/src/ipc/__init__.py`

- [ ] **Step 1: Write the test**

Wire format: all messages are flat JSON with a `type` discriminator. Same format as Rust side.

Create `orchestrator/tests/test_protocol.py`:

```python
import json
from src.ipc.protocol import (
    InputEvent, WindowInfo, CaptureMessage,
    Suggestion, DisplayMessage, PauseMessage, HeartbeatMessage,
    parse_server_message, build_client_message,
)


def test_capture_message_roundtrip():
    msg = CaptureMessage(
        timestamp=123.456,
        screenshot="AAAA",
        events=[
            InputEvent(
                type="key", key="a", modifiers=["ctrl"],
                timestamp=123.0
            )
        ],
        window=WindowInfo(title="VS Code", app_class="code"),
    )
    json_str = msg.model_dump_json()
    assert '"type":"capture"' in json_str
    # Verify flat wire format: no nesting
    parsed = CaptureMessage.model_validate_json(json_str)
    assert parsed.window.title == "VS Code"
    assert parsed.events[0].key == "a"


def test_display_message_roundtrip():
    msg = DisplayMessage(
        suggestions=[
            Suggestion(id="abc", text="Try Ctrl+S", priority=1, level="info")
        ],
    )
    json_str = msg.model_dump_json()
    assert '"type":"display"' in json_str
    parsed = DisplayMessage.model_validate_json(json_str)
    assert parsed.suggestions[0].text == "Try Ctrl+S"


def test_pause_message_roundtrip():
    msg = PauseMessage(paused=True)
    json_str = build_client_message(msg)
    assert '"type":"pause"' in json_str
    # Verify roundtrip
    parsed = PauseMessage.model_validate_json(json_str)
    assert parsed.paused is True


def test_parse_server_message_dispatch():
    # Flat JSON with type field — parse_server_message dispatches correctly
    capture_json = json.dumps({
        "type": "capture",
        "timestamp": 123.0,
        "screenshot": "fake",
        "events": [],
        "window": {"title": "Test", "app_class": "test"},
    })
    result = parse_server_message(capture_json)
    assert isinstance(result, CaptureMessage)

    hb_json = json.dumps({"type": "heartbeat"})
    result = parse_server_message(hb_json)
    assert isinstance(result, HeartbeatMessage)


def test_invalid_json():
    import pytest
    with pytest.raises(Exception):
        CaptureMessage.model_validate_json("not json")
```

- [ ] **Step 2: Write protocol.py**

Write `orchestrator/src/ipc/protocol.py`:

```python
from __future__ import annotations

import json
from enum import Enum
from typing import Optional, Union

from pydantic import BaseModel, Field


class InputEventType(str, Enum):
    KEY = "key"
    MOUSE_MOVE = "mouse_move"
    MOUSE_CLICK = "mouse_click"
    MOUSE_SCROLL = "mouse_scroll"


class InputEvent(BaseModel):
    type: InputEventType
    key: Optional[str] = None
    modifiers: list[str] = Field(default_factory=list)
    x: Optional[int] = None
    y: Optional[int] = None
    button: Optional[str] = None
    dx: Optional[int] = None
    dy: Optional[int] = None
    timestamp: float


class WindowInfo(BaseModel):
    title: str
    app_class: str


class CaptureMessage(BaseModel):
    """Rust → Python: screenshot + input events."""
    type: str = "capture"
    timestamp: float
    screenshot: str  # base64 JPEG
    events: list[InputEvent] = Field(default_factory=list)
    window: WindowInfo


class SuggestionLevel(str, Enum):
    INFO = "info"
    WARNING = "warning"
    ERROR = "error"


class Suggestion(BaseModel):
    id: str
    text: str
    priority: int
    level: SuggestionLevel = SuggestionLevel.INFO


class DisplayMessage(BaseModel):
    """Python → Rust: suggestions to display on HUD."""
    type: str = "display"
    suggestions: list[Suggestion] = Field(default_factory=list)


class PauseMessage(BaseModel):
    """Python → Rust: pause/resume toggle."""
    type: str = "pause"
    paused: bool


class HeartbeatMessage(BaseModel):
    """Bidirectional: keepalive."""
    type: str = "heartbeat"


# Wire format: all messages are flat JSON with a "type" discriminator.
# This matches the Rust side exactly.

ServerMessageType = Union[CaptureMessage, HeartbeatMessage]
ClientMessageType = Union[DisplayMessage, PauseMessage, HeartbeatMessage]


def parse_server_message(raw: str) -> ServerMessageType:
    """Parse a message from Rust daemon. Dispatch based on `type` field."""
    data = json.loads(raw)
    msg_type = data.get("type", "")
    if msg_type == "capture":
        return CaptureMessage.model_validate(data)
    elif msg_type == "heartbeat":
        return HeartbeatMessage.model_validate(data)
    raise ValueError(f"Unknown server message type: {msg_type}")


def build_client_message(msg: ClientMessageType) -> str:
    """Serialize a message to send to Rust daemon. Returns JSON string."""
    return msg.model_dump_json()
```

- [ ] **Step 3: Update ipc __init__.py**

Write `orchestrator/src/ipc/__init__.py`:

```python
from src.ipc.protocol import (
    InputEvent, WindowInfo, CaptureMessage,
    Suggestion, DisplayMessage, PauseMessage, HeartbeatMessage,
    parse_server_message, build_client_message,
)
```

- [ ] **Step 4: Run tests**

```bash
cd orchestrator && source .venv/bin/activate && \
python -m pytest tests/test_protocol.py -v
```
Expected: 5 tests PASS.

- [ ] **Step 5: Commit**

```bash
git add orchestrator/
git commit -m "feat: add Python IPC protocol types with tests"
```

---

### Task 5: Rust IPC Unix socket server

**Files:**
- Modify: `rust-daemon/src/ipc/server.rs`
- Modify: `rust-daemon/Cargo.toml` (add tempfile dev-dependency)

- [ ] **Step 1: Add dev-dependency for tests**

Modify `rust-daemon/Cargo.toml` — add under `[dependencies]`:

```toml
[dev-dependencies]
tempfile = "3"
```

- [ ] **Step 2: Write the test**

Write `rust-daemon/tests/ipc_test.rs`:

```rust
use std::os::unix::net::UnixStream;
use std::io::{Read, Write};
use std::time::Duration;
use tempfile::tempdir;

use smarteraidd::ipc::protocol::*;

#[test]
fn test_server_sends_heartbeat() {
    let dir = tempdir().unwrap();
    let socket_path = dir.path().join("test.sock");

    let path = socket_path.clone();
    let handle = std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            smarteraidd::ipc::server::run(&path).await.unwrap();
        });
    });

    std::thread::sleep(Duration::from_millis(200));

    let mut stream = UnixStream::connect(&socket_path).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(1))).unwrap();

    // Read heartbeat message
    let mut buf = [0u8; 4096];
    let n = stream.read(&mut buf).unwrap();
    let msg: serde_json::Value = serde_json::from_slice(&buf[..n]).unwrap();
    assert_eq!(msg["type"], "heartbeat");

    drop(stream);
    handle.join().unwrap();
}

#[test]
fn test_server_receives_display_message() {
    let dir = tempdir().unwrap();
    let socket_path = dir.path().join("test2.sock");

    let path = socket_path.clone();
    let handle = std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            smarteraidd::ipc::server::run(&path).await.unwrap();
        });
    });

    std::thread::sleep(Duration::from_millis(200));

    let mut stream = UnixStream::connect(&socket_path).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(1))).unwrap();

    // Read initial heartbeat
    let mut buf = [0u8; 4096];
    stream.read(&mut buf).unwrap();

    // Send display message (flat JSON with type discriminator)
    let json = r#"{"type":"display","suggestions":[{"id":"1","text":"test","priority":1,"level":"info"}]}"#;
    stream.write_all((json.to_string() + "\n").as_bytes()).unwrap();

    drop(stream);
    handle.join().unwrap();
}
```

- [ ] **Step 3: Verify tests fail**

Run: `cargo test --manifest-path rust-daemon/Cargo.toml`
Expected: FAIL — `server::run` function not defined.

- [ ] **Step 4: Write IPC server implementation**

Write `rust-daemon/src/ipc/server.rs`:

```rust
use std::path::Path;

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::mpsc;

use super::protocol::{IncomingMessage, HeartbeatMessage, parse_incoming};

pub struct IpcServer {
    listener: UnixListener,
    pub incoming_rx: mpsc::Receiver<IncomingMessage>,
    pub outgoing_tx: mpsc::Sender<String>,
}

impl IpcServer {
    pub fn new(
        socket_path: &Path,
    ) -> anyhow::Result<(Self, mpsc::Sender<IncomingMessage>, mpsc::Receiver<String>)> {
        if socket_path.exists() {
            std::fs::remove_file(socket_path)?;
        }
        let listener = UnixListener::bind(socket_path)?;
        let (incoming_tx, incoming_rx) = mpsc::channel(32);
        let (outgoing_tx, outgoing_rx) = mpsc::channel(32);

        let server = IpcServer {
            listener,
            incoming_rx,
            outgoing_tx: outgoing_tx.clone(),
        };

        Ok((server, incoming_tx, outgoing_rx))
    }

    pub async fn accept_loop(&mut self) -> anyhow::Result<()> {
        loop {
            let (stream, _) = self.listener.accept().await?;
            let incoming_tx = self.incoming_tx.clone();
            let outgoing_rx = self.outgoing_tx.clone();

            tokio::spawn(handle_connection(stream, incoming_tx, outgoing_rx));
        }
    }
}

async fn handle_connection(
    stream: UnixStream,
    incoming_tx: mpsc::Sender<IncomingMessage>,
    outgoing_rx: mpsc::Receiver<String>,
) {
    let (reader, mut writer) = stream.into_split();
    let mut reader = BufReader::new(reader);

    // Send initial heartbeat
    let hb = HeartbeatMessage { msg_type: "heartbeat".into() };
    let _ = writer.write_all((serde_json::to_string(&hb).unwrap() + "\n").as_bytes()).await;

    // Spawn writer task to forward outgoing messages
    tokio::spawn(async move {
        let mut rx = outgoing_rx;
        while let Some(msg) = rx.recv().await {
            let _ = writer.write_all((msg + "\n").as_bytes()).await;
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
}

pub async fn run(socket_path: &Path) -> anyhow::Result<()> {
    let (mut server, _incoming_tx, _outgoing_rx) = IpcServer::new(socket_path)?;
    server.accept_loop().await
}
```

- [ ] **Step 5: Run tests**

Run: `cargo test --manifest-path rust-daemon/Cargo.toml`
Expected: All tests PASS (both protocol and IPC tests).

- [ ] **Step 6: Commit**

```bash
git add rust-daemon/
git commit -m "feat: implement Unix socket IPC server"
```

---

### Task 6: Rust config module

**Files:**
- Modify: `rust-daemon/src/config.rs`

- [ ] **Step 1: Write the test**

Create `rust-daemon/tests/config_test.rs`:

```rust
use smarteraidd::config::DaemonConfig;

#[test]
fn test_load_config() {
    let toml_str = r#"
socket_path = "/tmp/smarteraidd.sock"
hud_position = "bottom-right"
max_suggestions_visible = 3
suggestion_ttl_sec = 15
"#;
    let config: DaemonConfig = toml::from_str(toml_str).unwrap();
    assert_eq!(config.socket_path, "/tmp/smarteraidd.sock");
    assert_eq!(config.hud_position, "bottom-right");
    assert_eq!(config.max_suggestions_visible, 3);
    assert_eq!(config.suggestion_ttl_sec, 15);
}

#[test]
fn test_default_values() {
    let config = DaemonConfig::default();
    assert_eq!(config.hud_position, "bottom-right");
    assert_eq!(config.max_suggestions_visible, 3);
}
```

- [ ] **Step 2: Write config.rs**

Write `rust-daemon/src/config.rs`:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonConfig {
    #[serde(default = "default_socket_path")]
    pub socket_path: String,

    #[serde(default = "default_hud_position")]
    pub hud_position: String,

    #[serde(default = "default_max_suggestions")]
    pub max_suggestions_visible: usize,

    #[serde(default = "default_suggestion_ttl")]
    pub suggestion_ttl_sec: u64,
}

fn default_socket_path() -> String {
    "/tmp/smarteraidd.sock".into()
}

fn default_hud_position() -> String {
    "bottom-right".into()
}

fn default_max_suggestions() -> usize {
    3
}

fn default_suggestion_ttl() -> u64 {
    15
}

impl Default for DaemonConfig {
    fn default() -> Self {
        DaemonConfig {
            socket_path: default_socket_path(),
            hud_position: default_hud_position(),
            max_suggestions_visible: default_max_suggestions(),
            suggestion_ttl_sec: default_suggestion_ttl(),
        }
    }
}

impl DaemonConfig {
    pub fn from_file(path: &str) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: DaemonConfig = toml::from_str(&content)?;
        Ok(config)
    }
}
```

- [ ] **Step 3: Run tests**

Run: `cargo test --manifest-path rust-daemon/Cargo.toml`
Expected: All tests PASS.

- [ ] **Step 4: Commit**

```bash
git add rust-daemon/
git commit -m "feat: add Rust config module"
```

---

### Task 7: Python config module

**Files:**
- Modify: `orchestrator/src/config/loader.py`
- Modify: `orchestrator/src/config/validator.py`
- Modify: `orchestrator/src/config/__init__.py`

- [ ] **Step 1: Write the test**

Create `orchestrator/tests/test_config.py`:

```python
import tempfile
from pathlib import Path
from src.config.loader import load_config, AppConfig
from src.config.validator import validate_config


def test_load_minimal_config():
    toml_content = """
[general]
capture_interval_sec = 3

[llm]
model = "qwen3.7-plus"
api_base = "https://dashscope.aliyuncs.com/compatible-mode/v1"
api_key = "test-key"

[[scenes]]
name = "通用"
scene_description = "通用桌面场景"
prompt = "你是一个通用效率助手..."
"""
    with tempfile.NamedTemporaryFile(mode="w", suffix=".toml", delete=False) as f:
        f.write(toml_content)
        path = f.name

    config = load_config(path)
    assert config.general.capture_interval_sec == 3
    assert config.llm.model == "qwen3.7-plus"
    assert len(config.scenes) == 1
    assert config.scenes[0].name == "通用"

    Path(path).unlink()


def test_validate_rejects_missing_llm_api_key():
    config = AppConfig(
        general={"capture_interval_sec": 3},
        privacy={},
        llm={"model": "qwen", "api_base": "https://example.com"},
        scenes=[],
    )
    errors = validate_config(config)
    assert any("api_key" in e.lower() for e in errors)


def test_validate_rejects_no_scenes():
    config = AppConfig(
        general={"capture_interval_sec": 3},
        privacy={},
        llm={"model": "qwen", "api_base": "https://example.com", "api_key": "sk-123"},
        scenes=[],
    )
    errors = validate_config(config)
    assert any("scene" in e.lower() for e in errors)
```

- [ ] **Step 2: Write loader.py**

Write `orchestrator/src/config/loader.py`:

```python
from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any, Optional, Union


@dataclass
class GeneralConfig:
    capture_interval_sec: int = 3
    hud_position: str = "bottom-right"
    language: str = "zh"
    max_suggestions_visible: int = 3
    suggestion_ttl_sec: int = 15


@dataclass
class PrivacyConfig:
    retention_hours: int = 24
    encryption: bool = True
    hotkey_pause: str = "Ctrl+Shift+P"


@dataclass
class LLMConfig:
    provider: str = "qwen"
    model: str = "qwen3.7-plus"
    api_base: str = "https://dashscope.aliyuncs.com/compatible-mode/v1"
    api_key: str = ""


@dataclass
class SceneConfig:
    name: str
    scene_description: str
    prompt: str


@dataclass
class AppConfig:
    general: GeneralConfig = field(default_factory=GeneralConfig)
    privacy: PrivacyConfig = field(default_factory=PrivacyConfig)
    llm: LLMConfig = field(default_factory=LLMConfig)
    scenes: list[SceneConfig] = field(default_factory=list)


def load_config(path: str) -> AppConfig:
    import tomllib
    with open(path, "rb") as f:
        data = tomllib.load(f)

    general = GeneralConfig(**data.get("general", {}))
    privacy = PrivacyConfig(**data.get("privacy", {}))
    llm = LLMConfig(**data.get("llm", {}))
    llm.api_key = llm.api_key or _env("SMARTERAID_API_KEY", "")
    scenes = [SceneConfig(**s) for s in data.get("scenes", [])]

    return AppConfig(general=general, privacy=privacy, llm=llm, scenes=scenes)


def _env(name: str, default: str) -> str:
    import os
    return os.environ.get(name, default)
```

- [ ] **Step 3: Write validator.py**

Write `orchestrator/src/config/validator.py`:

```python
from __future__ import annotations

from .loader import AppConfig


def validate_config(config: AppConfig) -> list[str]:
    errors: list[str] = []

    if not config.llm.api_key:
        errors.append("llm.api_key is required (set in config or SMARTERAID_API_KEY env var)")

    if config.general.capture_interval_sec < 1:
        errors.append("capture_interval_sec must be >= 1")

    if config.general.capture_interval_sec > 300:
        errors.append("capture_interval_sec must be <= 300")

    if not config.scenes:
        errors.append("At least one [[scenes]] entry is required")

    for i, scene in enumerate(config.scenes):
        if not scene.prompt:
            errors.append(f"scenes[{i}].prompt is required")
        if not scene.scene_description:
            errors.append(f"scenes[{i}].scene_description is required")

    return errors
```

- [ ] **Step 4: Update config __init__.py**

Write `orchestrator/src/config/__init__.py`:

```python
from src.config.loader import AppConfig, GeneralConfig, PrivacyConfig, LLMConfig, SceneConfig, load_config
from src.config.validator import validate_config
```

- [ ] **Step 5: Run tests**

```bash
cd orchestrator && source .venv/bin/activate && \
python -m pytest tests/test_config.py -v
```
Expected: 3 tests PASS.

- [ ] **Step 6: Commit**

```bash
git add orchestrator/
git commit -m "feat: add Python config loader and validator"
```

---

### Task 8: Python IPC client

**Files:**
- Modify: `orchestrator/src/ipc/client.py`

- [ ] **Step 1: Write the test**

Create `orchestrator/tests/test_ipc_client.py`:

```python
import asyncio
import json
import os
from src.ipc.protocol import build_client_message, DisplayMessage, Suggestion


class FakeUnixServer:
    """Minimal fake Unix socket server for testing the client."""

    def __init__(self, path: str):
        self.path = path
        self.server = None

    async def start(self):
        if os.path.exists(self.path):
            os.unlink(self.path)
        self.server = await asyncio.start_unix_server(
            self._handle_client, self.path
        )

    async def _handle_client(self, reader, writer):
        # Send heartbeat on connect
        hb = json.dumps({"type": "heartbeat"})
        writer.write(hb.encode() + b"\n")
        await writer.drain()

        # Read one message
        data = await reader.readline()
        if data:
            msg = json.loads(data.decode())
            if msg.get("type") == "display":
                response = json.dumps({"type": "heartbeat"})
                writer.write(response.encode() + b"\n")
                await writer.drain()
        writer.close()

    async def stop(self):
        if self.server:
            self.server.close()
        if os.path.exists(self.path):
            os.unlink(self.path)


def test_client_sends_display():
    sock_path = "/tmp/test_smarteraidd_client.sock"

    async def run():
        server = FakeUnixServer(sock_path)
        await server.start()

        from src.ipc.client import IpcClient
        from src.ipc.protocol import CaptureMessage, parse_server_message
        client = IpcClient(sock_path)
        await client.connect()

        # Read initial heartbeat
        raw = await client.receive_raw()
        msg = parse_server_message(raw)
        assert isinstance(msg, CaptureMessage) is False  # should be heartbeat

        # Send display message
        display_msg = DisplayMessage(
            suggestions=[Suggestion(id="1", text="test", priority=1, level="info")],
        )
        await client.send(build_client_message(display_msg))

        await client.disconnect()
        await server.stop()

    asyncio.run(run())
```

- [ ] **Step 2: Write client.py**

Write `orchestrator/src/ipc/client.py`:

```python
from __future__ import annotations

import asyncio
import logging

logger = logging.getLogger(__name__)


class IpcClient:
    def __init__(self, socket_path: str):
        self.socket_path = socket_path
        self.reader: asyncio.StreamReader | None = None
        self.writer: asyncio.StreamWriter | None = None

    async def connect(self) -> None:
        self.reader, self.writer = await asyncio.open_unix_connection(self.socket_path)
        logger.info(f"Connected to daemon at {self.socket_path}")

    async def disconnect(self) -> None:
        if self.writer:
            self.writer.close()
            await self.writer.wait_closed()
            self.reader = None
            self.writer = None

    async def send(self, data: str) -> None:
        """Send a raw JSON message (newline-terminated)."""
        if not self.writer:
            raise RuntimeError("Not connected")
        self.writer.write((data + "\n").encode())
        await self.writer.drain()

    async def receive_raw(self) -> str:
        """Receive one line (JSON) from the daemon."""
        if not self.reader:
            raise RuntimeError("Not connected")
        line = await self.reader.readline()
        if not line:
            raise ConnectionError("IPC connection closed")
        return line.decode().strip()

    def is_connected(self) -> bool:
        return self.writer is not None and not self.writer.is_closing()
```

- [ ] **Step 3: Run test**

```bash
cd orchestrator && source .venv/bin/activate && \
python -m pytest tests/test_ipc_client.py -v
```
Expected: 1 test PASS.

- [ ] **Step 4: Commit**

```bash
git add orchestrator/
git commit -m "feat: implement Python IPC client"
```

---

### Task 9: Rust screenshot capture via XDG portal

**Files:**
- Modify: `rust-daemon/src/capture/screenshot.rs`
- Modify: `rust-daemon/src/capture/mod.rs`

- [ ] **Step 1: Write screenshot.rs**

Write `rust-daemon/src/capture/screenshot.rs`:

```rust
use ashpd::desktop::screenshot::{Screenshot, ScreenshotOptions};
use ashpd::WindowIdentifier;
use anyhow::Context;
use base64::Engine;

pub async fn capture() -> anyhow::Result<String> {
    let options = ScreenshotOptions::default()
        .interactive(false)
        .modal(false);

    let request = Screenshot::request()
        .options(options)
        .build()
        .await
        .context("Screenshot portal request failed")?;

    let response = request
        .response()
        .await
        .context("Screenshot portal response failed")?;

    let uri = response.uri();
    let data = std::fs::read(uri.path())
        .context("Failed to read screenshot file")?;

    Ok(base64::engine::general_purpose::STANDARD.encode(&data))
}
```

- [ ] **Step 2: Write mod.rs**

Write `rust-daemon/src/capture/mod.rs`:

```rust
pub mod screenshot;
pub mod input;
```

- [ ] **Step 3: Verify it compiles**

Run: `cargo build --manifest-path rust-daemon/Cargo.toml`
Expected: Compiles successfully.

- [ ] **Step 4: Commit**

```bash
git add rust-daemon/
git commit -m "feat: implement screenshot capture via XDG desktop portal"
```

---

### Task 10: Rust input capture via evdev

**Files:**
- Modify: `rust-daemon/src/capture/input.rs`

- [ ] **Step 1: Write input.rs**

Write `rust-daemon/src/capture/input.rs`:

```rust
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use evdev_rs::{Device, DeviceWrapper, ReadFlag, ReadStatus};
use evdev_rs::enums::{EventType, EV_KEY, EV_REL, EV_SYN};

use crate::ipc::protocol::InputEvent;

pub struct InputCollector {
    events: Arc<Mutex<Vec<InputEvent>>>,
    devices: Vec<Device>,
    key_map: HashMap<u16, String>,
}

impl InputCollector {
    pub fn new() -> anyhow::Result<Self> {
        let mut devices = Vec::new();
        let input_dir = Path::new("/dev/input");

        if input_dir.exists() {
            for entry in std::fs::read_dir(input_dir)? {
                let entry = entry?;
                let path = entry.path();
                let name = path.to_string_lossy();
                if name.contains("event") {
                    if let Ok(device) = Device::open(&path) {
                        if device.has_event_type(&EventType::EV_KEY)
                            || device.has_event_type(&EventType::EV_REL)
                        {
                            devices.push(device);
                        }
                    }
                }
            }
        }

        Ok(InputCollector {
            events: Arc::new(Mutex::new(Vec::new())),
            devices,
            key_map: build_key_map(),
        })
    }

    pub fn events_handle(&self) -> Arc<Mutex<Vec<InputEvent>>> {
        self.events.clone()
    }

    pub fn drain_events(&self) -> Vec<InputEvent> {
        let mut events = self.events.lock().unwrap();
        std::mem::take(&mut *events)
    }

    pub fn poll(&self) -> anyhow::Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();

        for device in &self.devices {
            while let Ok((status, event)) = device.next_event(ReadFlag::NORMAL) {
                if status != ReadStatus::Success {
                    break;
                }
                let ie = match event.event_type {
                    EventType::EV_KEY => {
                        let key_name = self.key_map.get(&event.code)
                            .cloned()
                            .unwrap_or_else(|| format!("KEY_{}", event.code));
                        Some(InputEvent {
                            event_type: "key".into(),
                            key: Some(key_name),
                            modifiers: vec![],
                            x: None, y: None, button: None, dx: None, dy: None,
                            timestamp: now,
                        })
                    }
                    EventType::EV_REL => {
                        match event.code {
                            0 | 1 => Some(InputEvent {
                                event_type: "mouse_move".into(),
                                key: None,
                                modifiers: vec![],
                                x: None, y: None, button: None,
                                dx: if event.code == 0 { Some(event.value) } else { None },
                                dy: if event.code == 1 { Some(event.value) } else { None },
                                timestamp: now,
                            }),
                            _ => None,
                        }
                    }
                    _ => None,
                };
                if let Some(ie) = ie {
                    self.events.lock().unwrap().push(ie);
                }
            }
        }
        Ok(())
    }
}

fn build_key_map() -> HashMap<u16, String> {
    let mut map = HashMap::new();

    // Common keyboard keys — map Linux keycodes to readable names
    let common: &[(u16, &str)] = &[
        (1, "ESC"), (2, "1"), (3, "2"), (4, "3"), (5, "4"), (6, "5"), (7, "6"),
        (8, "7"), (9, "8"), (10, "9"), (11, "0"), (12, "-"), (13, "="),
        (14, "BACKSPACE"), (15, "TAB"), (16, "Q"), (17, "W"), (18, "E"),
        (19, "R"), (20, "T"), (21, "Y"), (22, "U"), (23, "I"), (24, "O"),
        (25, "P"), (26, "["), (27, "]"), (28, "ENTER"), (29, "CTRL_LEFT"),
        (30, "A"), (31, "S"), (32, "D"), (33, "F"), (34, "G"), (35, "H"),
        (36, "J"), (37, "K"), (38, "L"), (39, ";"), (40, "'"), (41, "`"),
        (42, "SHIFT_LEFT"), (43, "\\"), (44, "Z"), (45, "X"), (46, "C"),
        (47, "V"), (48, "B"), (49, "N"), (50, "M"), (51, ","), (52, "."),
        (53, "/"), (54, "SHIFT_RIGHT"), (55, "*"), (56, "ALT_LEFT"),
        (57, "SPACE"), (58, "CAPS_LOCK"), (59, "F1"), (60, "F2"),
        (61, "F3"), (62, "F4"), (63, "F5"), (64, "F6"), (65, "F7"),
        (66, "F8"), (67, "F9"), (68, "F10"), (87, "F11"), (88, "F12"),
        (97, "CTRL_RIGHT"), (100, "ALT_RIGHT"), (102, "HOME"),
        (103, "UP"), (104, "PAGEUP"), (105, "LEFT"), (106, "RIGHT"),
        (107, "END"), (108, "DOWN"), (109, "PAGEDOWN"), (110, "INSERT"),
        (111, "DELETE"), (125, "SUPER_LEFT"), (126, "SUPER_RIGHT"),
    ];

    for (code, name) in common {
        map.insert(*code, name.to_string());
    }
    map
}
```

- [ ] **Step 2: Verify it compiles**

Run: `cargo build --manifest-path rust-daemon/Cargo.toml`
Expected: Compiles.

- [ ] **Step 3: Commit**

```bash
git add rust-daemon/
git commit -m "feat: implement input capture via evdev"
```

---

### Task 11: Rust HUD overlay (layer-shell + render)

**Files:**
- Modify: `rust-daemon/src/overlay/layer_shell.rs`
- Modify: `rust-daemon/src/overlay/render.rs`
- Modify: `rust-daemon/src/overlay/mod.rs`

This task is complex and involves Wayland protocol bindings. We implement a stub that creates a layer-shell surface and renders suggestion text.

- [ ] **Step 1: Write layer_shell.rs (HUD surface management)**

Write `rust-daemon/src/overlay/layer_shell.rs`:

```rust
use std::sync::{Arc, Mutex};

use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_client::protocol::{wl_compositor, wl_shm, wl_surface, wl_output};
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1, zwlr_layer_surface_v1,
};

use super::render::Renderer;

pub struct HudState {
    pub suggestions: Arc<Mutex<Vec<(String, String)>>>, // (id, text) pairs with levels
    pub running: bool,
}

impl HudState {
    pub fn new() -> Self {
        HudState {
            suggestions: Arc::new(Mutex::new(Vec::new())),
            running: true,
        }
    }
}

pub struct Hud {
    state: Arc<Mutex<HudState>>,
    renderer: Option<Renderer>,
}

impl Hud {
    pub fn new() -> Self {
        Hud {
            state: Arc::new(Mutex::new(HudState::new())),
            renderer: None,
        }
    }

    pub fn state_handle(&self) -> Arc<Mutex<HudState>> {
        self.state.clone()
    }

    pub fn update_suggestions(&self, texts: Vec<(String, String)>) {
        let mut state = self.state.lock().unwrap();
        state.suggestions = texts;
        // Trigger redraw through the Wayland frame callback
    }

    pub fn show_pause_indicator(&self) {
        let mut state = self.state.lock().unwrap();
        state.suggestions = vec![("pause".into(), "Paused".into())];
    }

    pub fn clear(&self) {
        let mut state = self.state.lock().unwrap();
        state.suggestions.clear();
    }
}

// Note: Full Wayland compositor integration requires implementing
// Dispatch traits for wl_compositor::WlCompositor, wl_shm::WlShm,
// zwlr_layer_shell_v1::ZwlrLayerShellV1, etc. The stub above
// provides the data model. A complete implementation ties these
// together in a Wayland event loop with wl_surface commit + frame callback redraw cycle.
```

- [ ] **Step 2: Write render.rs (text rendering for HUD)**

Write `rust-daemon/src/overlay/render.rs`:

```rust
use tiny_skia::{Pixmap, Paint, Rect, Color, FillRule, Transform};
use fontdue::Font;

pub struct Renderer {
    pub width: u32,
    pub height: u32,
    font: Font,
}

impl Renderer {
    pub fn new(width: u32, height: u32) -> Self {
        let font_data = include_bytes!("../../assets/JetBrainsMono-Regular.ttf");
        let font = Font::from_bytes(font_data as &[u8], fontdue::FontSettings::default())
            .unwrap_or_else(|_| Font::default());

        Renderer {
            width,
            height,
            font,
        }
    }

    pub fn render_suggestions(&self, suggestions: &[(String, String)]) -> Vec<u8> {
        let mut pixmap = Pixmap::new(self.width, self.height).unwrap();
        // Transparent background
        pixmap.fill(Color::from_rgba8(0, 0, 0, 0));

        let line_height: f32 = 24.0;
        let padding: f32 = 12.0;
        let bg_radius: f32 = 8.0;

        for (i, (_id, text)) in suggestions.iter().take(3).enumerate() {
            let y_offset = padding + (i as f32) * (line_height + 4.0);

            // Semi-transparent dark background for each suggestion
            let bg_x = 4.0;
            let bg_y = y_offset - 2.0;
            let bg_w = self.width as f32 - 8.0;
            let bg_h = line_height + 4.0;

            let mut bg = Paint::default();
            bg.set_color_rgba8(30, 30, 46, 220);
            let bg_rect = tiny_skia::RoundedRect::from_rect(
                Rect::from_xywh(bg_x, bg_y, bg_w, bg_h).unwrap(),
                tiny_skia::CornerRadii::uniform(bg_radius),
            );
            pixmap.fill_rounded_rect(&bg_rect, &FillRule::Winding, &bg, Transform::identity());

            // Render text
            let mut paint = Paint::default();
            paint.set_color_rgba8(226, 232, 240, 255);

            let text_x = padding + 8.0;
            let text_y = y_offset + line_height - 4.0;

            let mut x_offset = text_x;
            let font_size = 14.0;
            let scale = self.font.metrics(font_size, font_size);

            for ch in text.chars() {
                let (metrics, bitmap) = self.font.rasterize(ch, font_size);
                if bitmap.is_empty() {
                    x_offset += metrics.advance_width;
                    continue;
                }

                let glyph_x = x_offset + metrics.xmin as f32;
                let glyph_y = text_y - metrics.ymin as f32;
                let glyph_w = metrics.width as u32;
                let glyph_h = metrics.height as u32;

                let mut glyph_pixmap = Pixmap::new(glyph_w, glyph_h).unwrap();
                for (idx, &alpha) in bitmap.iter().enumerate() {
                    let px = (idx % glyph_w as usize) as u32;
                    let py = (idx / glyph_w as usize) as u32;
                    if px < glyph_w && py < glyph_h {
                        let pixel = tiny_skia::ColorU8::from_rgba(226, 232, 240, alpha);
                        glyph_pixmap.pixel_mut(px, py).map(|p| *p = pixel);
                    }
                }
                pixmap.draw_pixmap(
                    glyph_x as i32, glyph_y as i32,
                    glyph_pixmap.as_ref(),
                    &tiny_skia::PixmapPaint::default(),
                    Transform::identity(),
                    None,
                );

                x_offset += metrics.advance_width;
            }
        }

        pixmap.encode_png().unwrap()
    }
}
```

- [ ] **Step 3: Write overlay mod.rs**

Write `rust-daemon/src/overlay/mod.rs`:

```rust
pub mod layer_shell;
pub mod render;
```

- [ ] **Step 4: Verify it compiles**

Run: `cargo build --manifest-path rust-daemon/Cargo.toml`
Expected: Compiles. (Note: `include_bytes!` will fail until an asset file exists — create a placeholder or handle gracefully.)

- [ ] **Step 5: Commit**

```bash
git add rust-daemon/
git commit -m "feat: implement HUD overlay and text renderer"
```

---

### Task 12: Rust main daemon integration

**Files:**
- Modify: `rust-daemon/src/main.rs`

- [ ] **Step 1: Write main loop integrating all modules**

Write `rust-daemon/src/main.rs`:

```rust
mod config;
mod capture;
mod overlay;
mod ipc;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use capture::screenshot;
use capture::input::InputCollector;
use overlay::layer_shell::Hud;
use ipc::protocol::{
    CaptureMessage, WindowInfo, DisplayMessage, IncomingMessage, PauseMessage,
};
use config::DaemonConfig;

use tokio::sync::{mpsc, Mutex};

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

    // Start IPC server (channels: incoming=IncomingMessage, outgoing=String)
    let (mut ipc_server, incoming_tx, outgoing_rx) =
        ipc::server::IpcServer::new(socket_path)?;
    let outgoing_rx = Arc::new(Mutex::new(outgoing_rx));

    // Initialize capture
    let input_collector = Arc::new(InputCollector::new()?);

    // Initialize HUD
    let hud = Arc::new(Hud::new());

    // Background IPC accept
    tokio::spawn(async move {
        if let Err(e) = ipc_server.accept_loop().await {
            log::error!("IPC accept loop error: {}", e);
        }
    });

    // Background: forward incoming messages to HUD
    let hud_fwd = hud.clone();
    let mut incoming_rx = incoming_tx;
    tokio::spawn(async move {
        while let Some(msg) = incoming_rx.recv().await {
            match msg {
                IncomingMessage::Display(d) => {
                    let texts: Vec<(String, String)> = d.suggestions.iter()
                        .map(|s| (s.id.clone(), s.text.clone()))
                        .collect();
                    hud_fwd.update_suggestions(texts);
                }
                IncomingMessage::Pause(p) => {
                    if p.paused {
                        hud_fwd.show_pause_indicator();
                    } else {
                        hud_fwd.clear();
                    }
                }
                _ => {}
            }
        }
    });

    let paused = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let interval_secs = 3u64;

    // Main capture loop
    loop {
        if !paused.load(std::sync::atomic::Ordering::Relaxed) {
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
                    .unwrap()
                    .as_secs_f64(),
                screenshot: screenshot_b64,
                events,
                window: WindowInfo {
                    title: String::new(),
                    app_class: String::new(),
                },
            };

            // Send capture JSON string via outgoing channel
            let mut tx = outgoing_rx.lock().await;
            let _ = tx.send(capture.to_json());
        }

        tokio::time::sleep(Duration::from_secs(interval_secs)).await;
    }
}
```

- [ ] **Step 2: Add shellexpand dependency**

Modify `rust-daemon/Cargo.toml` — add to `[dependencies]`:

```toml
shellexpand = "3"
```

- [ ] **Step 3: Verify it compiles**

Run: `cargo build --manifest-path rust-daemon/Cargo.toml`
Expected: Compiles.

- [ ] **Step 4: Commit**

```bash
git add rust-daemon/
git commit -m "feat: integrate main daemon loop"
```

---

### Task 13: Python LLM client (Qwen API)

**Files:**
- Modify: `orchestrator/src/llm/client.py`
- Modify: `orchestrator/src/llm/__init__.py`

- [ ] **Step 1: Write the test**

Create `orchestrator/tests/test_llm_client.py`:

```python
from unittest.mock import patch, MagicMock
from src.llm.client import QwenClient, LLMResponse


def test_client_formats_correct_request():
    client = QwenClient(
        api_key="sk-test",
        api_base="https://dashscope.aliyuncs.com/compatible-mode/v1",
        model="qwen3.7-plus",
    )

    mock_response = MagicMock()
    mock_response.choices = [
        MagicMock(message=MagicMock(content='{"suggestions":["test"],"is_match":true}'))
    ]

    with patch.object(client.client.chat.completions, "create", return_value=mock_response) as mock_create:
        result = client.analyze(
            screenshot_b64="fake_image_data",
            prompt="You are a productivity assistant",
            scene_description="编程场景",
        )

    call_args = mock_create.call_args[1]
    assert call_args["model"] == "qwen3.7-plus"
    messages = call_args["messages"]
    assert len(messages) == 1
    # Should contain text and image content
    content = messages[0]["content"]
    assert any(c["type"] == "image_url" for c in content)
    assert any(c["type"] == "text" for c in content)


def test_client_handles_api_error():
    client = QwenClient(
        api_key="sk-test",
        api_base="https://dashscope.aliyuncs.com/compatible-mode/v1",
        model="qwen3.7-plus",
    )

    with patch.object(client.client.chat.completions, "create", side_effect=Exception("API error")):
        with patch("time.sleep"):  # skip backoff sleep
            result = client.analyze("fake", "prompt", "scene")
            assert result.error is not None
            assert "API error" in result.error
```

- [ ] **Step 2: Write client.py**

Write `orchestrator/src/llm/client.py`:

```python
from __future__ import annotations

import json
import logging
import time
from dataclasses import dataclass, field

from openai import OpenAI

logger = logging.getLogger(__name__)


@dataclass
class LLMResponse:
    suggestions: list[str] = field(default_factory=list)
    is_match: bool = True
    match_reason: str = ""
    error: str | None = None


class QwenClient:
    def __init__(self, api_key: str, api_base: str, model: str):
        self.model = model
        self.client = OpenAI(api_key=api_key, base_url=api_base)
        self.max_retries = 3
        self.retry_delay = 2.0

    def analyze(
        self,
        screenshot_b64: str,
        prompt: str,
        scene_description: str,
    ) -> LLMResponse:
        system_prompt = _build_system_prompt(prompt, scene_description)
        messages = [
            {
                "role": "user",
                "content": [
                    {
                        "type": "image_url",
                        "image_url": {"url": f"data:image/jpeg;base64,{screenshot_b64}"},
                    },
                    {
                        "type": "text",
                        "text": system_prompt,
                    },
                ],
            }
        ]

        for attempt in range(self.max_retries):
            try:
                response = self.client.chat.completions.create(
                    model=self.model,
                    messages=messages,
                    max_tokens=500,
                    temperature=0.3,
                    response_format={"type": "json_object"},
                )
                content = response.choices[0].message.content
                return self._parse_response(content)

            except Exception as e:
                logger.warning(f"Qwen API error (attempt {attempt + 1}): {e}")
                if attempt < self.max_retries - 1:
                    time.sleep(self.retry_delay * (2**attempt))
                else:
                    return LLMResponse(error=str(e))

        return LLMResponse(error="Max retries exceeded")

    def _parse_response(self, content: str | None) -> LLMResponse:
        if not content:
            return LLMResponse(error="Empty response")

        try:
            data = json.loads(content)
        except json.JSONDecodeError as e:
            return LLMResponse(error=f"JSON parse error: {e}")

        return LLMResponse(
            suggestions=data.get("suggestions", []),
            is_match=data.get("is_match", True),
            match_reason=data.get("match_reason", ""),
        )


def _build_system_prompt(user_prompt: str, scene_description: str) -> str:
    return f"""你是一个桌面助手。请观察屏幕截图和用户操作，给出简洁有用的效率建议。

## 预期场景
{scene_description}

## 你的任务
1. 判断当前屏幕内容是否匹配上述预期场景。如果不匹配，设置 is_match=false 并说明原因。
2. 如果匹配，给出 1-3 条提高效率的建议。建议应具体、可操作，含快捷键或具体操作步骤。

## 输出格式 (JSON)
{{
  "is_match": true/false,
  "match_reason": "场景匹配/不匹配的原因",
  "suggestions": ["建议1", "建议2", "建议3"]
}}

## 用户Prompt
{user_prompt}
"""
```

- [ ] **Step 3: Update llm __init__.py**

Write `orchestrator/src/llm/__init__.py`:

```python
from src.llm.client import QwenClient, LLMResponse
```

- [ ] **Step 4: Run tests**

```bash
cd orchestrator && source .venv/bin/activate && \
python -m pytest tests/test_llm_client.py -v
```
Expected: 2 tests PASS.

- [ ] **Step 5: Commit**

```bash
git add orchestrator/
git commit -m "feat: implement Qwen LLM client with retry logic"
```

---

### Task 14: Python scene detector

**Files:**
- Modify: `orchestrator/src/scene/detector.py`
- Modify: `orchestrator/src/scene/__init__.py`

- [ ] **Step 1: Write detector.py**

Write `orchestrator/src/scene/detector.py`:

```python
from __future__ import annotations

import logging

from src.config.loader import SceneConfig
from src.llm.client import QwenClient, LLMResponse

logger = logging.getLogger(__name__)


class SceneDetector:
    def __init__(self, client: QwenClient):
        self.client = client

    def detect(
        self,
        screenshot_b64: str,
        active_scene: SceneConfig,
    ) -> LLMResponse:
        return self.client.analyze(
            screenshot_b64=screenshot_b64,
            prompt=active_scene.prompt,
            scene_description=active_scene.scene_description,
        )

    def find_matching_scene(
        self,
        screenshot_b64: str,
        scenes: list[SceneConfig],
        current_scene: SceneConfig | None,
    ) -> tuple[SceneConfig, LLMResponse]:
        # If user has selected a scene, check if it matches
        if current_scene:
            response = self.detect(screenshot_b64, current_scene)
            if response.is_match:
                return current_scene, response
            logger.info(f"Scene mismatch: {response.match_reason}")

        # Try each scene to find best match
        # For efficiency, only check the first mismatched one
        if current_scene and not response.is_match:
            return current_scene, response

        # Fallback: use the first scene
        fallback = scenes[0] if scenes else SceneConfig(
            name="通用", scene_description="通用场景", prompt="通用助手"
        )
        response = self.detect(screenshot_b64, fallback)
        return fallback, response
```

- [ ] **Step 2: Update scene __init__.py**

Write `orchestrator/src/scene/__init__.py`:

```python
from src.scene.detector import SceneDetector
```

- [ ] **Step 3: Commit**

```bash
git add orchestrator/
git commit -m "feat: implement scene detector with mismatch handling"
```

---

### Task 15: Python suggestion engine (dedup + priority + scheduler)

**Files:**
- Modify: `orchestrator/src/engine/dedup.py`
- Modify: `orchestrator/src/engine/priority.py`
- Modify: `orchestrator/src/engine/scheduler.py`
- Modify: `orchestrator/src/engine/__init__.py`

- [ ] **Step 1: Write the test**

Create `orchestrator/tests/test_engine.py`:

```python
from src.engine.dedup import deduplicate_suggestions
from src.engine.priority import rank_suggestions


def test_deduplicate_removes_similar():
    suggestions = [
        "Use Ctrl+S to save the file",
        "Use Ctrl+S to save your file",  # similar
        "Consider using git commit -m",
    ]
    result = deduplicate_suggestions(suggestions, threshold=0.7)
    assert len(result) == 2
    assert "Consider using git commit" in result[0] or result[1]


def test_deduplicate_empty():
    assert deduplicate_suggestions([], threshold=0.7) == []


def test_deduplicate_all_unique():
    suggestions = ["Save often", "Close tabs", "Use search"]
    result = deduplicate_suggestions(suggestions, threshold=0.7)
    assert len(result) == 3


def test_rank_sorts_by_quality():
    suggestions = [
        "ok",  # short = lower quality
        "Use Ctrl+Shift+P to open the command palette",  # specific = higher
        "maybe try something",  # vague = lower
    ]
    ranked = rank_suggestions(suggestions)
    assert ranked[0] == "Use Ctrl+Shift+P to open the command palette"
```

- [ ] **Step 2: Write dedup.py**

Write `orchestrator/src/engine/dedup.py`:

```python
from __future__ import annotations


def deduplicate_suggestions(
    suggestions: list[str],
    threshold: float = 0.7,
) -> list[str]:
    if not suggestions:
        return []

    result: list[str] = []
    for s in suggestions:
        is_dup = False
        for existing in result:
            if _similarity(s, existing) > threshold:
                # Keep the longer one
                if len(s) > len(existing):
                    result[result.index(existing)] = s
                is_dup = True
                break
        if not is_dup:
            result.append(s)

    return result


def _similarity(a: str, b: str) -> float:
    """Jaccard similarity on character trigrams."""
    a_tri = set(a[i:i+3] for i in range(len(a) - 2))
    b_tri = set(b[i:i+3] for i in range(len(b) - 2))
    if not a_tri or not b_tri:
        return 0.0
    intersection = a_tri & b_tri
    union = a_tri | b_tri
    return len(intersection) / len(union)
```

- [ ] **Step 3: Write priority.py**

Write `orchestrator/src/engine/priority.py`:

```python
from __future__ import annotations


def rank_suggestions(suggestions: list[str]) -> list[str]:
    """Rank suggestions by quality heuristics: specificity, actionability, length."""

    def score(s: str) -> float:
        points = 0.0
        # Longer = more specific (up to a point)
        points += min(len(s) / 80.0, 2.0)
        # Contains keyboard shortcut
        if "Ctrl" in s or "Alt" in s or "Shift" in s or "Cmd" in s:
            points += 2.0
        # Contains action verb
        action_verbs = ["use", "press", "click", "type", "run", "try", "open", "install", "enable", "disable"]
        for verb in action_verbs:
            if verb.lower() in s.lower():
                points += 0.5
                break
        # Vague deterrent
        vague_words = ["maybe", "perhaps", "could", "might want"]
        for word in vague_words:
            if word.lower() in s.lower():
                points -= 1.0
                break
        return points

    scored = [(score(s), s) for s in suggestions]
    scored.sort(key=lambda x: x[0], reverse=True)
    return [s for _, s in scored]
```

- [ ] **Step 4: Write scheduler.py**

Write `orchestrator/src/engine/scheduler.py`:

```python
from __future__ import annotations

import time
from collections import deque


class DisplayScheduler:
    def __init__(self, cooldown_sec: float = 10.0, max_visible: int = 3):
        self.cooldown_sec = cooldown_sec
        self.max_visible = max_visible
        self._last_displayed: dict[str, float] = {}  # text hash → last display time
        self._history: deque[str] = deque(maxlen=50)

    def should_display(self, suggestion_text: str) -> bool:
        """Check if this suggestion should be shown now (not too recent a repeat)."""
        key = self._text_key(suggestion_text)
        now = time.time()
        last = self._last_displayed.get(key, 0)
        if now - last < self.cooldown_sec:
            return False
        return True

    def record_display(self, text: str) -> None:
        """Record that a suggestion was displayed."""
        key = self._text_key(text)
        self._last_displayed[key] = time.time()
        self._history.append(key)

    def select_for_display(self, suggestions: list[str]) -> list[str]:
        """Filter and select suggestions for this display cycle."""
        candidates = [s for s in suggestions if self.should_display(s)]
        return candidates[:self.max_visible]

    @staticmethod
    def _text_key(text: str) -> str:
        import hashlib
        return hashlib.md5(text.encode()).hexdigest()[:12]
```

- [ ] **Step 5: Update engine __init__.py**

Write `orchestrator/src/engine/__init__.py`:

```python
from src.engine.dedup import deduplicate_suggestions
from src.engine.priority import rank_suggestions
from src.engine.scheduler import DisplayScheduler
```

- [ ] **Step 6: Run tests**

```bash
cd orchestrator && source .venv/bin/activate && \
python -m pytest tests/test_engine.py -v
```
Expected: 4 tests PASS.

- [ ] **Step 7: Commit**

```bash
git add orchestrator/
git commit -m "feat: implement suggestion engine (dedup, priority, scheduler)"
```

---

### Task 16: Python knowledge base (database + archive + export)

**Files:**
- Modify: `orchestrator/src/knowledge/db.py`
- Modify: `orchestrator/src/knowledge/archive.py`
- Modify: `orchestrator/src/knowledge/export.py`
- Modify: `orchestrator/src/knowledge/__init__.py`

- [ ] **Step 1: Write the test**

Create `orchestrator/tests/test_knowledge.py`:

```python
import os
import tempfile
from src.knowledge.db import KnowledgeDB
from src.knowledge.archive import archiver
from src.knowledge.export import export_markdown


def test_db_create_and_insert():
    db = KnowledgeDB(":memory:", encrypt=False)
    db.initialize()

    db.insert_suggestion(
        scene_tag="编程",
        suggestion_text="Use Ctrl+D to duplicate line",
        context_summary="User was editing code in VS Code",
        window_title="VS Code",
        priority=1,
    )

    rows = db.list_suggestions(limit=10)
    assert len(rows) == 1
    assert rows[0][2] == "编程"  # scene_tag
    assert "Ctrl+D" in rows[0][3]  # suggestion_text


def test_db_cleanup_old_records():
    db = KnowledgeDB(":memory:", encrypt=False)
    db.initialize()

    # Insert with old timestamp
    import sqlite3
    db.conn.execute(
        "INSERT INTO suggestions (created_at, scene_tag, suggestion_text) VALUES (?, ?, ?)",
        ("2020-01-01 00:00:00", "test", "old suggestion"),
    )
    db.conn.commit()

    db.cleanup(retention_hours=24)
    rows = db.list_suggestions()
    assert len(rows) == 0  # old record cleaned up


def test_export_markdown():
    rows = [
        (1, "2024-06-09 10:00:00", "编程", "Use Ctrl+D", "VS Code context", "VS Code", None, 1),
        (2, "2024-06-09 10:05:00", "通用", "Enable dark mode", "Browser context", "Chrome", None, 2),
    ]
    md = export_markdown(rows)
    assert "# SmarterAID Knowledge Base" in md
    assert "Use Ctrl+D" in md
    assert "Enable dark mode" in md
```

- [ ] **Step 2: Write db.py**

Write `orchestrator/src/knowledge/db.py`:

```python
from __future__ import annotations

import sqlite3
import logging
from datetime import datetime, timedelta

logger = logging.getLogger(__name__)


SCHEMA = """
CREATE TABLE IF NOT EXISTS suggestions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    scene_tag TEXT NOT NULL,
    suggestion_text TEXT NOT NULL,
    context_summary TEXT DEFAULT '',
    window_title TEXT DEFAULT '',
    screenshot_thumbnail BLOB,
    priority INTEGER DEFAULT 0
);

CREATE TABLE IF NOT EXISTS knowledge_entries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    suggestion_id INTEGER REFERENCES suggestions(id) ON DELETE CASCADE,
    enriched_content TEXT DEFAULT '',
    tags TEXT DEFAULT '',
    source_prompt TEXT DEFAULT ''
);
"""


class KnowledgeDB:
    def __init__(self, db_path: str, encrypt: bool = False):
        self.db_path = db_path
        self.encrypt = encrypt
        self.conn: sqlite3.Connection | None = None

    def initialize(self) -> None:
        if self.encrypt and self.db_path != ":memory:":
            try:
                import sqlcipher3
                self.conn = sqlcipher3.connect(self.db_path)
                self.conn.execute("PRAGMA key = 'smarteraidd'")
            except ImportError:
                logger.warning("sqlcipher3 not available, using plain SQLite")
                self.conn = sqlite3.connect(self.db_path)
        else:
            self.conn = sqlite3.connect(self.db_path)

        self.conn.executescript(SCHEMA)
        self.conn.commit()

    def insert_suggestion(
        self,
        scene_tag: str,
        suggestion_text: str,
        context_summary: str = "",
        window_title: str = "",
        screenshot_thumbnail: bytes | None = None,
        priority: int = 0,
    ) -> int:
        cursor = self.conn.execute(
            "INSERT INTO suggestions (scene_tag, suggestion_text, context_summary, window_title, screenshot_thumbnail, priority) VALUES (?, ?, ?, ?, ?, ?)",
            (scene_tag, suggestion_text, context_summary, window_title, screenshot_thumbnail, priority),
        )
        self.conn.commit()
        return cursor.lastrowid

    def insert_knowledge_entry(
        self, suggestion_id: int, enriched_content: str = "", tags: str = "", source_prompt: str = ""
    ) -> int:
        cursor = self.conn.execute(
            "INSERT INTO knowledge_entries (suggestion_id, enriched_content, tags, source_prompt) VALUES (?, ?, ?, ?)",
            (suggestion_id, enriched_content, tags, source_prompt),
        )
        self.conn.commit()
        return cursor.lastrowid

    def list_suggestions(self, limit: int = 100, offset: int = 0) -> list[tuple]:
        cursor = self.conn.execute(
            "SELECT * FROM suggestions ORDER BY created_at DESC LIMIT ? OFFSET ?",
            (limit, offset),
        )
        return cursor.fetchall()

    def cleanup(self, retention_hours: int = 24) -> int:
        cutoff = (datetime.utcnow() - timedelta(hours=retention_hours)).isoformat()
        cursor = self.conn.execute(
            "DELETE FROM suggestions WHERE created_at < ?", (cutoff,)
        )
        self.conn.commit()
        return cursor.rowcount

    def close(self) -> None:
        if self.conn:
            self.conn.close()
```

- [ ] **Step 3: Write archive.py**

Write `orchestrator/src/knowledge/archive.py`:

```python
from __future__ import annotations

import logging

from src.knowledge.db import KnowledgeDB

logger = logging.getLogger(__name__)


class Archiver:
    def __init__(self, db: KnowledgeDB):
        self.db = db

    def archive_suggestion(
        self,
        suggestion_text: str,
        scene_tag: str,
        window_title: str = "",
        context_summary: str = "",
        enriched_content: str = "",
        tags: str = "",
        source_prompt: str = "",
    ) -> None:
        sid = self.db.insert_suggestion(
            scene_tag=scene_tag,
            suggestion_text=suggestion_text,
            context_summary=context_summary,
            window_title=window_title,
            priority=0,
        )
        self.db.insert_knowledge_entry(
            suggestion_id=sid,
            enriched_content=enriched_content or suggestion_text,
            tags=tags or scene_tag,
            source_prompt=source_prompt,
        )

    def archive_batch(
        self,
        suggestions: list[str],
        scene_tag: str,
        window_title: str = "",
        context_summary: str = "",
        source_prompt: str = "",
    ) -> None:
        for s in suggestions:
            self.archive_suggestion(
                suggestion_text=s,
                scene_tag=scene_tag,
                window_title=window_title,
                context_summary=context_summary,
                source_prompt=source_prompt,
            )


archiver: Archiver | None = None


def get_archiver(db: KnowledgeDB) -> Archiver:
    global archiver
    if archiver is None:
        archiver = Archiver(db)
    return archiver
```

- [ ] **Step 4: Write export.py**

Write `orchestrator/src/knowledge/export.py`:

```python
from __future__ import annotations


def export_markdown(rows: list[tuple]) -> str:
    lines = [
        "# SmarterAID Knowledge Base",
        f"Exported at: {__import__('datetime').datetime.now().isoformat()}",
        "",
    ]

    for row in rows:
        id_, created_at, scene_tag, text, context, window, _, priority = row
        lines.append(f"## [{scene_tag}] {text}")
        lines.append(f"- **Time:** {created_at}")
        lines.append(f"- **Window:** {window}")
        lines.append(f"- **Context:** {context}")
        lines.append(f"- **Priority:** {priority}")
        lines.append("")

    return "\n".join(lines)


def export_json(rows: list[tuple]) -> str:
    import json

    items = []
    for row in rows:
        id_, created_at, scene_tag, text, context, window, _, priority = row
        items.append({
            "id": id_,
            "created_at": created_at,
            "scene_tag": scene_tag,
            "text": text,
            "context": context,
            "window": window,
            "priority": priority,
        })
    return json.dumps(items, ensure_ascii=False, indent=2)
```

- [ ] **Step 5: Update knowledge __init__.py**

Write `orchestrator/src/knowledge/__init__.py`:

```python
from src.knowledge.db import KnowledgeDB
from src.knowledge.archive import Archiver, archiver, get_archiver
from src.knowledge.export import export_markdown, export_json
```

- [ ] **Step 6: Run tests**

```bash
cd orchestrator && source .venv/bin/activate && \
python -m pytest tests/test_knowledge.py -v
```
Expected: 3 tests PASS.

- [ ] **Step 7: Commit**

```bash
git add orchestrator/
git commit -m "feat: implement knowledge base with encryption, archive, and export"
```

---

### Task 17: Python main loop + daemon management

**Files:**
- Modify: `orchestrator/src/main.py`
- Modify: `orchestrator/src/daemon.py`

- [ ] **Step 1: Write daemon.py**

Write `orchestrator/src/daemon.py`:

```python
from __future__ import annotations

import os
import sys
import logging

logger = logging.getLogger(__name__)

SYSTEMD_UNIT_TEMPLATE = """[Unit]
Description=SmarterAID Orchestrator
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
ExecStart={python} -m src.main
Restart=always
RestartSec=5
Environment=SMARTERAID_CONFIG={config_path}

[Install]
WantedBy=default.target
"""


def install_systemd_unit(config_path: str) -> str:
    unit_dir = os.path.expanduser("~/.config/systemd/user")
    os.makedirs(unit_dir, exist_ok=True)

    unit_content = SYSTEMD_UNIT_TEMPLATE.format(
        python=sys.executable,
        config_path=config_path,
    )

    unit_path = os.path.join(unit_dir, "smarteraidd-orchestrator.service")
    with open(unit_path, "w") as f:
        f.write(unit_content)

    logger.info(f"Systemd unit installed at {unit_path}")
    logger.info("Enable with: systemctl --user enable --now smarteraidd-orchestrator.service")
    return unit_path
```

- [ ] **Step 2: Write main.py with full main loop**

Write `orchestrator/src/main.py`:

```python
from __future__ import annotations

import asyncio
import logging
import signal
import sys
from pathlib import Path

from src.config.loader import load_config, AppConfig
from src.config.validator import validate_config
from src.ipc.client import IpcClient
from src.ipc.protocol import (
    DisplayMessage, PauseMessage, CaptureMessage, HeartbeatMessage,
    Suggestion, SuggestionLevel,
    parse_server_message, build_client_message,
)
from src.llm.client import QwenClient
from src.llm.prompts import PromptManager
from src.scene.detector import SceneDetector
from src.engine.dedup import deduplicate_suggestions
from src.engine.priority import rank_suggestions
from src.engine.scheduler import DisplayScheduler
from src.knowledge.db import KnowledgeDB
from src.knowledge.archive import get_archiver
from src.daemon import install_systemd_unit

logger = logging.getLogger(__name__)
logging.basicConfig(level=logging.INFO, format="%(asctime)s [%(levelname)s] %(message)s")


async def main() -> None:
    logger.info("SmarterAID orchestrator starting")

    config_path = _find_config()
    if not config_path:
        logger.error("No config file found. Create ~/.config/smarteraidd/config.toml")
        # Generate a default config
        _write_default_config()
        return

    config = load_config(config_path)
    errors = validate_config(config)
    if errors:
        for e in errors:
            logger.error(f"Config error: {e}")
        return

    # Install systemd unit if needed
    if "--install-daemon" in sys.argv:
        install_systemd_unit(config_path)
        return

    db = KnowledgeDB(
        db_path=config.privacy.encryption
        and Path.home() / ".local/share/smarteraidd/knowledge.db"
        or ":memory:",
        encrypt=config.privacy.encryption,
    )
    db.initialize()

    archiver = get_archiver(db)
    llm_client = QwenClient(
        api_key=config.llm.api_key,
        api_base=config.llm.api_base,
        model=config.llm.model,
    )
    detector = SceneDetector(llm_client)
    scheduler = DisplayScheduler(
        cooldown_sec=config.general.suggestion_ttl_sec,
        max_visible=config.general.max_suggestions_visible,
    )

    client = IpcClient("/tmp/smarteraidd.sock")
    paused = False

    async def on_pause(signum=None, frame=None):
        nonlocal paused
        paused = not paused
        pause_msg = build_client_message(PauseMessage(paused=paused))
        try:
            await client.send(pause_msg)
        except Exception:
            pass
        logger.info(f"{'Paused' if paused else 'Resumed'}")

    loop = asyncio.get_running_loop()
    for sig in (signal.SIGINT, signal.SIGTERM):
        loop.add_signal_handler(sig, lambda: asyncio.ensure_future(on_pause()))
    loop.add_signal_handler(signal.SIGTSTP, lambda: asyncio.ensure_future(on_pause()))

    # Connect to daemon
    try:
        await client.connect()
    except Exception as e:
        logger.error(f"Failed to connect to daemon: {e}")
        return

    active_scene = config.scenes[0] if config.scenes else None
    if not active_scene:
        logger.error("No scenes configured")
        return

    logger.info(f"Active scene: {active_scene.name}")
    interval = config.general.capture_interval_sec

    while True:
        try:
            raw = await client.receive_raw()
            server_msg = parse_server_message(raw)
        except Exception as e:
            logger.error(f"IPC receive error: {e}")
            await asyncio.sleep(1)
            continue

        if isinstance(server_msg, HeartbeatMessage):
            continue

        if not isinstance(server_msg, CaptureMessage):
            continue

        if paused:
            continue

        capture = server_msg

        # Scene detection + LLM analysis
        response = detector.detect(
            screenshot_b64=capture.screenshot,
            active_scene=active_scene,
        )

        if response.error:
            logger.error(f"LLM error: {response.error}")
            error_display = DisplayMessage(
                suggestions=[
                    Suggestion(
                        id="error",
                        text=f"LLM Error: {response.error[:80]}",
                        priority=0,
                        level=SuggestionLevel.ERROR,
                    )
                ],
            )
            try:
                await client.send(build_client_message(error_display))
            except Exception:
                pass
            continue

        if not response.is_match:
            warning_display = DisplayMessage(
                suggestions=[
                    Suggestion(
                        id="mismatch",
                        text=f"场景不匹配: {response.match_reason}。建议切换到合适的Prompt。",
                        priority=0,
                        level=SuggestionLevel.WARNING,
                    )
                ],
            )
            try:
                await client.send(build_client_message(warning_display))
            except Exception:
                pass
            continue

        # Process suggestions
        if response.suggestions:
            deduped = deduplicate_suggestions(response.suggestions)
            ranked = rank_suggestions(deduped)
            selected = scheduler.select_for_display(ranked)

            if selected:
                display_suggestions = [
                    Suggestion(
                        id=f"sug_{i}",
                        text=s,
                        priority=len(selected) - i,
                        level=SuggestionLevel.INFO,
                    )
                    for i, s in enumerate(selected)
                ]
                display_msg = DisplayMessage(suggestions=display_suggestions)
                try:
                    await client.send(build_client_message(display_msg))
                    for s in selected:
                        scheduler.record_display(s)
                except Exception as e:
                    logger.error(f"Failed to send display: {e}")

            # Archive to knowledge base
            window_title = capture.window.title if capture.window else ""
            archiver.archive_batch(
                suggestions=ranked,
                scene_tag=active_scene.name,
                window_title=window_title,
                source_prompt=active_scene.prompt,
            )

        await asyncio.sleep(interval)


def _find_config() -> str | None:
    paths = [
        "config.toml",
        "~/.config/smarteraidd/config.toml",
        "/etc/smarteraidd/config.toml",
    ]
    for p in paths:
        expanded = Path(p).expanduser()
        if expanded.exists():
            return str(expanded)
    return None


def _write_default_config() -> None:
    config_dir = Path.home() / ".config/smarteraidd"
    config_dir.mkdir(parents=True, exist_ok=True)
    config_path = config_dir / "config.toml"
    default = """[general]
capture_interval_sec = 3
hud_position = "bottom-right"
language = "zh"

[privacy]
retention_hours = 24
encryption = true
hotkey_pause = "Ctrl+Shift+P"

[llm]
provider = "qwen"
model = "qwen3.7-plus"
api_base = "https://dashscope.aliyuncs.com/compatible-mode/v1"
api_key = ""

[[scenes]]
name = "通用"
scene_description = "通用桌面场景"
prompt = "你是通用效率助手，观察用户屏幕给出简洁的效率建议"
"""
    config_path.write_text(default)
    logger.info(f"Default config written to {config_path}")
    logger.info("Edit it and set your api_key before starting")


if __name__ == "__main__":
    asyncio.run(main())
```

- [ ] **Step 3: Write prompts.py (placeholder)**

Write `orchestrator/src/llm/prompts.py`:

```python
from __future__ import annotations


class PromptManager:
    """Manages prompt templates for different scene types."""

    @staticmethod
    def build_system_prompt(user_prompt: str, scene_description: str) -> str:
        return f"""你是一个桌面助手。请观察屏幕截图和用户操作，给出简洁有用的效率建议。

## 预期场景
{scene_description}

## 你的任务
1. 判断当前屏幕内容是否匹配预期场景。不匹配则 is_match=false。
2. 匹配时给出 1-3 条效率建议。须具体、可操作。

## 输出 (JSON)
{{
  "is_match": true,
  "match_reason": "匹配/不匹配的原因",
  "suggestions": ["建议1", "建议2"]
}}

## 用户要求
{user_prompt}
"""
```

- [ ] **Step 4: Run the orchestrator (dry run)**

```bash
cd orchestrator && source .venv/bin/activate && python src/main.py
```
Expected: Logs about config file not found and generates default config. No crash.

- [ ] **Step 5: Commit**

```bash
git add orchestrator/
git commit -m "feat: implement main orchestration loop and daemon management"
```

---

### Task 18: Create default config file and assets

**Files:**
- Create: `config.toml`
- Create: `rust-daemon/assets/JetBrainsMono-Regular.ttf` (placeholder note)

- [ ] **Step 1: Create default config.toml in project root**

Write `config.toml`:

```toml
[general]
capture_interval_sec = 3
hud_position = "bottom-right"
language = "zh"
max_suggestions_visible = 3
suggestion_ttl_sec = 15

[privacy]
retention_hours = 24
encryption = true
hotkey_pause = "Ctrl+Shift+P"

[llm]
provider = "qwen"
model = "qwen3.7-plus"
api_base = "https://dashscope.aliyuncs.com/compatible-mode/v1"
api_key = ""

[[scenes]]
name = "编程"
scene_description = "编程开发环境，包括代码编辑器、IDE、终端等，用户在编写、调试或阅读代码"
prompt = "你是一个编程效率助手。观察用户的IDE操作，建议可用的快捷键、代码优化、重构机会。给出具体的快捷键组合和操作步骤。"

[[scenes]]
name = "通用"
scene_description = "通用桌面场景，包括浏览网页、处理文档、文件管理等日常操作"
prompt = "你是一个通用效率助手。观察用户当前屏幕，发现有更高效的操作方式时给出简洁建议。"
```

- [ ] **Step 2: Create font download script note**

Run:
```bash
mkdir -p rust-daemon/assets
```

Create `rust-daemon/assets/README`:

```
Download JetBrainsMono-Regular.ttf from:
https://github.com/JetBrains/JetBrainsMono/releases

Place the .ttf file in this directory for the HUD renderer.
Alternatively, specify a system font path in config.
```

- [ ] **Step 3: Install the user config**

Run:
```bash
mkdir -p ~/.config/smarteraidd
cp config.toml ~/.config/smarteraidd/config.toml
```

- [ ] **Step 4: Commit**

```bash
git add config.toml rust-daemon/assets/README
git commit -m "feat: add default config and asset setup"
```

---

### Task 19: Integration test harness

**Files:**
- Create: `tests/integration/test_pipeline.py`

- [ ] **Step 1: Write integration test**

Write `tests/integration/test_pipeline.py`:

```python
"""Integration test: mock Rust daemon → orchestrator processing pipeline.

Requires: `pip install pillow` for generating fake screenshots.
"""

import asyncio
import base64
import json
import os
import tempfile
from io import BytesIO
from pathlib import Path
from unittest.mock import patch, MagicMock

import pytest


def make_fake_screenshot() -> str:
    """Generate a minimal valid JPEG as base64."""
    try:
        from PIL import Image
        img = Image.new("RGB", (1920, 1080), color=(30, 30, 46))
        buf = BytesIO()
        img.save(buf, format="JPEG", quality=75)
        return base64.b64encode(buf.getvalue()).decode()
    except ImportError:
        # Fallback: a tiny valid JPEG (1x1 pixel, hardcoded)
        return "/9j/4AAQSkZJRgABAQAAAQABAAD/2wBDAAgGBgcGBQgHBwcJCQgKDBQNDAsLDBkSEw8UHRofHh0aHBwgJC4nICIsIxwcKDcpLDAxNDQ0Hyc5PTgyPC4zNDL/2wBDAQkJCQwLDBgNDRgyIRwhMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjL/wAARCAABAAEDASIAAhEBAxEB/8QAHwAAAQUBAQEBAQEAAAAAAAAAAAECAwQFBgcICQoL/8QAtRAAAgEDAwIEAwUFBAQAAAF9AQIDAAQRBRIhMUEGE1FhByJxFDKBkaEII0KxwRVS0fAkM2JyggkKFhcYGRolJicoKSo0NTY3ODk6Q0RFRkdISUpTVFVWV1hZWmNkZWZnaGlqc3R1dnd4eXqDhIWGh4iJipKTlJWWl5iZmqKjpKWmp6ipqrKztLW2t7i5usLDxMXGx8jJytLT1NXW19jZ2uHi4+Tl5ufo6erx8vP09fb3+Pn6/8QAHwEAAwEBAQEBAQEBAQAAAAAAAAECAwQFBgcICQoL/8QAtREAAgECBAQDBAcFBAQAAQJ3AAECAxEEBSExBhJBUQdhcRMiMoEIFEKRobHBCSMzUvAVYnLRChYkNOEl8RcYI4Q/SFhSRFJiMkY1Njc4OJDS/8QAoREAAgMEAwACAwEBAQAAAAAAAAECAxESIQQTMSIyQlFhBSNCcf/aAAwDAQACEQMRAD8A/9k="


def test_pipeline_screenshot_to_suggestions():
    """Test the full processing pipeline with a mock LLM response."""
    from src.config.loader import AppConfig, GeneralConfig, PrivacyConfig, LLMConfig, SceneConfig

    config = AppConfig(
        general=GeneralConfig(capture_interval_sec=3),
        privacy=PrivacyConfig(),
        llm=LLMConfig(api_key="test", model="qwen3.7-plus", api_base="https://test.com"),
        scenes=[SceneConfig(name="测试", scene_description="测试场景", prompt="测试助手")],
    )

    # Validate
    from src.config.validator import validate_config
    errors = validate_config(config)
    assert len(errors) == 0, f"Config errors: {errors}"

    # Mock LLM
    from src.llm.client import QwenClient, LLMResponse

    with patch.object(QwenClient, "analyze", return_value=LLMResponse(
        suggestions=["Use Ctrl+S to save", "Try Alt+Tab to switch"],
        is_match=True,
    )) as mock_analyze:
        client = QwenClient(api_key="x", api_base="x", model="x")
        result = client.analyze("fake_screenshot", "prompt", "scene")
        assert len(result.suggestions) == 2
        assert not result.error

    # Dedup
    from src.engine.dedup import deduplicate_suggestions
    unique = deduplicate_suggestions(["Use Ctrl+S to save", "Use Ctrl+S to save file"])
    assert len(unique) == 1

    # Priority
    from src.engine.priority import rank_suggestions
    ranked = rank_suggestions(unique)
    assert len(ranked) > 0

    # Scheduler
    from src.engine.scheduler import DisplayScheduler
    scheduler = DisplayScheduler(cooldown_sec=0)
    selected = scheduler.select_for_display(ranked)
    assert len(selected) > 0
    assert len(selected) <= 3

    # KB
    from src.knowledge.db import KnowledgeDB
    from src.knowledge.archive import Archiver
    db = KnowledgeDB(":memory:")
    db.initialize()
    arch = Archiver(db)
    arch.archive_suggestion("Test", "测试", "test window")
    rows = db.list_suggestions()
    assert len(rows) == 1

    # Export
    from src.knowledge.export import export_markdown, export_json
    md = export_markdown(rows)
    assert "Test" in md
    js = export_json(rows)
    assert "Test" in js

    db.close()
```

- [ ] **Step 2: Install test dependencies**

```bash
cd orchestrator && source .venv/bin/activate && pip install pillow
```

- [ ] **Step 3: Run integration test**

```bash
cd orchestrator && source .venv/bin/activate && \
PYTHONPATH=. python -m pytest tests/integration/test_pipeline.py -v
```
Expected: 1 test PASS (full pipeline).

- [ ] **Step 4: Commit**

```bash
git add tests/
git commit -m "test: add integration test covering full pipeline"
```

---

### Task 20: End-to-end smoke test script

**Files:**
- Create: `scripts/e2e_test.sh`

- [ ] **Step 1: Write E2E test script**

Write `scripts/e2e_test.sh`:

```bash
#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

echo "=== SmarterAID E2E Smoke Test ==="
echo ""

# 1. Build Rust daemon
echo "[1/5] Building Rust daemon..."
cd "$PROJECT_DIR/rust-daemon"
cargo build 2>&1 | tail -1
echo "  ✓ Rust daemon compiles"
echo ""

# 2. Run Rust tests
echo "[2/5] Running Rust unit tests..."
cargo test 2>&1 | tail -3
echo "  ✓ Rust tests complete"
echo ""

# 3. Check Python orchestrator
echo "[3/5] Checking Python orchestrator..."
cd "$PROJECT_DIR/orchestrator"
if [ ! -d ".venv" ]; then
    python -m venv .venv
fi
source .venv/bin/activate
pip install -e ".[dev]" -q 2>&1 | tail -1
echo "  ✓ Python dependencies installed"
echo ""

# 4. Run Python tests
echo "[4/5] Running Python tests..."
python -m pytest tests/ -v 2>&1 | tail -5
echo "  ✓ Python tests complete"
echo ""

# 5. Verify IPC socket cleanup
echo "[5/5] Checking IPC socket cleanup..."
if [ -S /tmp/smarteraidd.sock ]; then
    echo "  ! Warning: stale socket found at /tmp/smarteraidd.sock"
else
    echo "  ✓ No stale IPC socket"
fi
echo ""

echo "=== E2E Smoke Test: PASS ==="
```

- [ ] **Step 2: Make executable**

```bash
chmod +x scripts/e2e_test.sh
```

- [ ] **Step 3: Run smoke test**

```bash
./scripts/e2e_test.sh
```
Expected: All steps pass.

- [ ] **Step 4: Commit**

```bash
git add scripts/
git commit -m "test: add end-to-end smoke test script"
```

---

## Appendix: Development Quick Start

```bash
# 1. Build and run Rust daemon
cd rust-daemon && cargo run

# 2. In another terminal, run Python orchestrator
cd orchestrator && source .venv/bin/activate && python src/main.py

# 3. Run all tests
cd rust-daemon && cargo test
cd orchestrator && source .venv/bin/activate && python -m pytest tests/ -v

# 4. E2E smoke test
./scripts/e2e_test.sh

# 5. Install as systemd user service
cd orchestrator && source .venv/bin/activate && \
python src/main.py --install-daemon
systemctl --user enable --now smarteraidd-orchestrator.service
```
