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
