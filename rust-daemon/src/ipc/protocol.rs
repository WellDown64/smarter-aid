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

/// Rust -> Python: screenshot + input events
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CaptureMessage {
    #[serde(rename = "type")]
    pub msg_type: String, // "capture"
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

/// Python -> Rust: suggestions to display
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DisplayMessage {
    #[serde(rename = "type")]
    pub msg_type: String, // "display"
    pub suggestions: Vec<Suggestion>,
}

impl DisplayMessage {
    pub fn from_json(json: &str) -> serde_json::Result<Self> {
        serde_json::from_str(json)
    }
}

/// Python -> Rust: pause/resume toggle
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PauseMessage {
    #[serde(rename = "type")]
    pub msg_type: String, // "pause"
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
    pub msg_type: String, // "heartbeat"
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
        _ => Err(serde::de::Error::custom(format!(
            "unknown message type: {}",
            msg_type
        ))),
    }
}
