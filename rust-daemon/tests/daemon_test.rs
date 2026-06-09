#[test]
fn test_config_loads_from_toml_string() {
    let toml_str = r#"
socket_path = "/tmp/test_smarteraidd.sock"
hud_position = "bottom-right"
max_suggestions_visible = 3
suggestion_ttl_sec = 15
"#;
    let config: smarteraidd::config::DaemonConfig = toml::from_str(toml_str).unwrap();
    assert_eq!(config.socket_path, "/tmp/test_smarteraidd.sock");
    assert_eq!(config.hud_position, "bottom-right");
    assert_eq!(config.max_suggestions_visible, 3);
    assert_eq!(config.suggestion_ttl_sec, 15);
}

#[test]
fn test_full_module_graph() {
    // Verify all modules are accessible from the library root
    // config
    let config = smarteraidd::config::DaemonConfig::default();
    assert_eq!(config.socket_path, "/tmp/smarteraidd.sock");

    // capture
    let collector = smarteraidd::capture::input::InputCollector::new();
    assert!(collector.is_ok());

    // overlay
    let hud = smarteraidd::overlay::layer_shell::Hud::new_headless();
    let state = hud.state_handle();
    let state = state.lock().unwrap();
    assert!(state.suggestions.is_empty());

    // ipc
    // protocol types should serialize/deserialize
    let msg = smarteraidd::ipc::protocol::CaptureMessage {
        msg_type: "capture".into(),
        timestamp: 123.0,
        screenshot: "test".into(),
        events: vec![],
        window: smarteraidd::ipc::protocol::WindowInfo {
            title: "Test".into(),
            app_class: "test".into(),
        },
    };
    let json = msg.to_json();
    let parsed: smarteraidd::ipc::protocol::CaptureMessage =
        serde_json::from_str(&json).unwrap();
    assert_eq!(parsed.window.title, "Test");
}
