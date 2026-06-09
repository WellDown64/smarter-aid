use smarteraidd::overlay::render::Renderer;

#[test]
fn test_render_empty_suggestions() {
    let renderer = Renderer::new(300, 200);
    let output = renderer.render_suggestions(&[]);
    assert!(!output.is_empty());
    // Should be a valid PNG
    assert_eq!(&output[0..4], &[0x89, b'P', b'N', b'G']);
}

#[test]
fn test_render_single_suggestion() {
    let renderer = Renderer::new(300, 200);
    let suggestions = vec![("id1".into(), "Try Ctrl+S".into())];
    let output = renderer.render_suggestions(&suggestions);
    assert!(!output.is_empty());
    assert_eq!(&output[0..4], &[0x89, b'P', b'N', b'G']);
}

#[test]
fn test_render_multiple_suggestions() {
    let renderer = Renderer::new(300, 200);
    let suggestions = vec![
        ("id1".into(), "Suggestion 1".into()),
        ("id2".into(), "Suggestion 2".into()),
        ("id3".into(), "Suggestion 3".into()),
        ("id4".into(), "Should be capped at 3".into()),
    ];
    let output = renderer.render_suggestions(&suggestions);
    assert!(!output.is_empty());
    assert_eq!(&output[0..4], &[0x89, b'P', b'N', b'G']);
}

#[test]
fn test_renderer_new_dimensions() {
    let renderer = Renderer::new(400, 300);
    assert_eq!(renderer.width, 400);
    assert_eq!(renderer.height, 300);
}
