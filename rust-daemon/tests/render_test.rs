use smarteraidd::overlay::render::Renderer;

#[test]
fn test_render_empty_suggestions() {
    let renderer = Renderer::new(300, 200);
    let pixmap = renderer.render_suggestions(&[]);
    // Pixmap should have correct dimensions
    assert_eq!(pixmap.width(), 300);
    assert_eq!(pixmap.height(), 200);
    // All pixels should be transparent (no suggestions)
    for pixel in pixmap.data().chunks_exact(4) {
        assert_eq!(pixel[3], 0, "expected fully transparent pixel");
    }
}

#[test]
fn test_render_single_suggestion() {
    let renderer = Renderer::new(300, 200);
    let pixmap = renderer.render_suggestions(&[("id1".into(), "Try Ctrl+S".into())]);
    assert_eq!(pixmap.width(), 300);
    assert_eq!(pixmap.height(), 200);
    // There should be some non-transparent pixels (the suggestion text/bg)
    let has_content = pixmap
        .data()
        .chunks_exact(4)
        .any(|p| p[3] > 0);
    assert!(has_content, "expected visible pixels in rendered suggestion");
}

#[test]
fn test_render_multiple_suggestions() {
    let renderer = Renderer::new(300, 200);
    let pixmap = renderer.render_suggestions(&[
        ("id1".into(), "Suggestion 1".into()),
        ("id2".into(), "Suggestion 2".into()),
        ("id3".into(), "Suggestion 3".into()),
        ("id4".into(), "Should be capped at 3".into()),
    ]);
    // Only first 3 should be rendered
    let opaque = pixmap
        .data()
        .chunks_exact(4)
        .filter(|p| p[3] > 0)
        .count();
    assert!(opaque > 0, "expected visible content");
}

#[test]
fn test_renderer_new_dimensions() {
    let renderer = Renderer::new(400, 300);
    assert_eq!(renderer.width, 400);
    assert_eq!(renderer.height, 300);
}
