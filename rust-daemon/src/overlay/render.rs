use tiny_skia::{Color, Paint, Pixmap, Rect, Transform};

pub struct Renderer {
    pub width: u32,
    pub height: u32,
}

impl Renderer {
    pub fn new(width: u32, height: u32) -> Self {
        Renderer { width, height }
    }

    pub fn render_suggestions(&self, suggestions: &[(String, String)]) -> Vec<u8> {
        let mut pixmap = Pixmap::new(self.width, self.height).unwrap();
        // Transparent background
        pixmap.fill(Color::from_rgba8(0, 0, 0, 0));

        let line_height: f32 = 24.0;
        let padding: f32 = 12.0;

        for (i, (_id, text)) in suggestions.iter().take(3).enumerate() {
            let y_offset = padding + (i as f32) * (line_height + 6.0);

            // Semi-transparent dark background
            let bg_x = 4.0;
            let bg_y = y_offset - 2.0;
            let bg_w = self.width as f32 - 8.0;
            let bg_h = line_height + 4.0;

            let mut bg_paint = Paint::default();
            bg_paint.set_color_rgba8(30, 30, 46, 220);
            let bg_rect = Rect::from_xywh(bg_x, bg_y, bg_w, bg_h).unwrap();
            pixmap.fill_rect(bg_rect, &bg_paint, Transform::identity(), None);

            // Simple text rendering using pixel drawing
            let text_x = padding + 8.0;
            let text_y = y_offset + line_height - 4.0;

            let mut text_paint = Paint::default();
            text_paint.set_color_rgba8(226, 232, 240, 255);
            // Draw a simple text indicator (full font rendering requires a font file)
            // For now, render a colored rectangle as text placeholder
            let text_w = (text.len() as f32 * 8.0).min(bg_w - 20.0);
            let text_rect =
                Rect::from_xywh(text_x, text_y - 10.0, text_w, 12.0).unwrap();
            pixmap.fill_rect(text_rect, &text_paint, Transform::identity(), None);
        }

        pixmap.encode_png().unwrap()
    }
}
