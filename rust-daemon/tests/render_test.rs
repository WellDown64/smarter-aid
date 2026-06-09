use smarteraidd::overlay::render::Renderer;

#[test]
fn test_render_empty_suggestions() {
    let renderer = Renderer::new(300, 200);
    let result = renderer.render(&[]);
    assert_eq!(result.pixmap.width(), 300);
    assert_eq!(result.needed_height, 200);
    for pixel in result.pixmap.data().chunks_exact(4) {
        assert_eq!(pixel[3], 0, "expected fully transparent pixel");
    }
}

#[test]
fn test_render_single_suggestion() {
    let renderer = Renderer::new(300, 200);
    let result = renderer.render(&[("id1".into(), "Try Ctrl+S".into())]);
    assert_eq!(result.pixmap.width(), 300);
    assert!(result.needed_height >= 40); // at least one pill
    let has_content = result
        .pixmap
        .data()
        .chunks_exact(4)
        .any(|p| p[3] > 0);
    assert!(has_content, "expected visible pixels");
}

#[test]
fn test_render_multiple_suggestions() {
    let renderer = Renderer::new(300, 200);
    let result = renderer.render(&[
        ("id1".into(), "S1".into()),
        ("id2".into(), "S2".into()),
        ("id3".into(), "S3".into()),
        ("id4".into(), "S4".into()),
    ]);
    let opaque = result
        .pixmap
        .data()
        .chunks_exact(4)
        .filter(|p| p[3] > 0)
        .count();
    assert!(opaque > 0, "expected visible content");
    assert!(result.needed_height >= 100); // 3 pills + gaps
}

#[test]
fn test_renderer_new_dimensions() {
    let renderer = Renderer::new(400, 300);
    assert_eq!(renderer.width, 400);
    assert_eq!(renderer.height, 300);
}
