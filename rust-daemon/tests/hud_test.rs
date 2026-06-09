use smarteraidd::overlay::layer_shell::Hud;

#[test]
fn test_hud_creation() {
    let hud = Hud::new();
    let state = hud.state_handle();
    let state = state.lock().unwrap();
    assert!(state.suggestions.is_empty());
    assert!(state.running);
}

#[test]
fn test_hud_update_suggestions() {
    let hud = Hud::new();
    hud.update_suggestions(vec![
        ("id1".into(), "Test 1".into()),
        ("id2".into(), "Test 2".into()),
    ]);
    let state = hud.state_handle();
    let state = state.lock().unwrap();
    assert_eq!(state.suggestions.len(), 2);
}

#[test]
fn test_hud_pause_and_clear() {
    let hud = Hud::new();
    hud.update_suggestions(vec![("id1".into(), "Test".into())]);
    hud.show_pause_indicator();
    {
        let state = hud.state_handle();
        let state = state.lock().unwrap();
        assert_eq!(state.suggestions[0].1, "Paused");
    }
    hud.clear();
    {
        let state = hud.state_handle();
        let state = state.lock().unwrap();
        assert!(state.suggestions.is_empty());
    }
}
