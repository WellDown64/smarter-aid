use smarteraidd::overlay::render::Renderer;

#[test]
fn test_render_empty_suggestions() {
    let mut renderer = Renderer::new(800, 130);
    let result = renderer.render(&[]);
    assert_eq!(result.pixmap.width(), 800);
    // Height should be just padding when no suggestions
    assert!(result.needed_height <= 20);
    for pixel in result.pixmap.data().chunks_exact(4) {
        assert_eq!(pixel[3], 0, "expected fully transparent pixel");
    }
}

#[test]
fn test_render_single_suggestion() {
    let mut renderer = Renderer::new(800, 130);
    let result = renderer.render(&[("id1".into(), "Try Ctrl+S to save the file".into())]);
    assert_eq!(result.pixmap.width(), 800);
    assert!(result.needed_height >= 30); // at least one line
    let has_content = result.pixmap.data().chunks_exact(4).any(|p| p[3] > 0);
    assert!(has_content, "expected visible pixels");
}

#[test]
fn test_render_multiple_suggestions() {
    let mut renderer = Renderer::new(800, 130);
    let result = renderer.render(&[
        ("id1".into(), "Suggestion one".into()),
        ("id2".into(), "Suggestion two".into()),
        ("id3".into(), "Suggestion three".into()),
    ]);
    let opaque = result.pixmap.data().chunks_exact(4).filter(|p| p[3] > 0).count();
    assert!(opaque > 0, "expected visible content");
    // Three suggestions should be taller than one
    assert!(result.needed_height >= 80);
}

#[test]
fn test_renderer_dimensions() {
    let renderer = Renderer::new(800, 130);
    assert_eq!(renderer.width, 800);
    assert_eq!(renderer.height, 130);
}

#[test]
fn test_adaptive_height_for_long_text() {
    let mut renderer = Renderer::new(400, 130); // narrow — forces wrapping
    let long_text = "This is a very long suggestion that should wrap to multiple lines because the surface is quite narrow";
    let result = renderer.render(&[("id".into(), long_text.into())]);
    // With wrapping, height should be larger than a single line
    assert!(result.needed_height >= 50, "long text should wrap and increase height, got {}", result.needed_height);
}
