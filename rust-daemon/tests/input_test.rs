use smarteraidd::capture::input::InputCollector;

#[test]
fn test_input_collector_creation() {
    // InputCollector should be creatable even without real devices
    let collector = InputCollector::new();
    // On systems without /dev/input, it should return Ok with empty device list
    // On systems with /dev/input, it should enumerate devices
    assert!(collector.is_ok());
}

#[test]
fn test_drain_returns_empty_initially() {
    let collector = InputCollector::new().unwrap();
    let events = collector.drain_events();
    assert!(events.is_empty());
}

#[test]
fn test_events_handle_cloneable() {
    let collector = InputCollector::new().unwrap();
    let handle1 = collector.events_handle();
    let handle2 = collector.events_handle();
    // Both handles should point to the same Arc
    handle1.lock().unwrap().push(smarteraidd::ipc::protocol::InputEvent {
        event_type: "key".into(),
        key: Some("A".into()),
        modifiers: vec![],
        x: None, y: None, button: None, dx: None, dy: None,
        timestamp: 1.0,
    });
    assert_eq!(handle2.lock().unwrap().len(), 1);
}
