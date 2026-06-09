use smarteraidd::config::DaemonConfig;

#[test]
fn test_load_config() {
    let toml_str = r#"
socket_path = "/tmp/smarteraidd.sock"
hud_position = "bottom-right"
max_suggestions_visible = 3
suggestion_ttl_sec = 15
capture_interval_sec = 5
"#;
    let config: DaemonConfig = toml::from_str(toml_str).unwrap();
    assert_eq!(config.socket_path, "/tmp/smarteraidd.sock");
    assert_eq!(config.hud_position, "bottom-right");
    assert_eq!(config.max_suggestions_visible, 3);
    assert_eq!(config.suggestion_ttl_sec, 15);
    assert_eq!(config.capture_interval_sec, 5);
}

#[test]
fn test_default_values() {
    let config = DaemonConfig::default();
    assert_eq!(config.hud_position, "bottom-right");
    assert_eq!(config.max_suggestions_visible, 3);
    assert_eq!(config.capture_interval_sec, 3);
}
