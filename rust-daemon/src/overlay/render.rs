use fontdue::{Font, FontSettings};
use tiny_skia::{Color, Paint, Pixmap, Rect, Transform};

pub struct Renderer {
    pub width: u32,
    pub height: u32,
    font: Option<Font>,
}

impl Renderer {
    pub fn new(width: u32, height: u32) -> Self {
        Renderer {
            width,
            height,
            font: Self::load_font(),
        }
    }

    fn load_font() -> Option<Font> {
        // CJK fonts first — primary language is Chinese
        let candidates: &[&str] = &[
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/TTF/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/wenquanyi/wqy-microhei/WenQuanYiMicroHei.ttf",
            "/usr/share/fonts/adobe-source-han-sans/SourceHanSansSC-Regular.otf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        ];
        for raw in candidates {
            let path = shellexpand::tilde(raw);
            if let Ok(bytes) = std::fs::read(path.as_ref()) {
                if let Ok(font) = Font::from_bytes(bytes, FontSettings::default()) {
                    log::info!("Loaded font: {}", raw);
                    return Some(font);
                }
            }
        }
        log::warn!("No system font found; HUD text will use placeholder rectangles");
        None
    }

    pub fn render_suggestions(&self, suggestions: &[(String, String)]) -> Pixmap {
        let mut pixmap = Pixmap::new(self.width, self.height).unwrap();
        pixmap.fill(Color::from_rgba8(0, 0, 0, 0));

        for (i, (_id, text)) in suggestions.iter().take(3).enumerate() {
            let y_base = 8.0 + (i as f32) * 32.0;

            // Semi-transparent dark pill background
            let bg_x = 4.0;
            let bg_y = y_base;
            let bg_w = self.width as f32 - 8.0;
            let bg_h = 28.0;

            let mut bg_paint = Paint::default();
            bg_paint.set_color_rgba8(30, 30, 46, 220);
            let bg_rect = Rect::from_xywh(bg_x, bg_y, bg_w, bg_h).unwrap();
            pixmap.fill_rect(bg_rect, &bg_paint, Transform::identity(), None);

            let text_x = 16.0;
            let text_y = y_base + 19.0;

            if let Some(font) = &self.font {
                self.draw_text(&mut pixmap, font, text, text_x, text_y, 14.0);
            } else {
                let tw = (text.len() as f32 * 7.0).min(bg_w - 24.0);
                let mut tp = Paint::default();
                tp.set_color_rgba8(226, 232, 240, 255);
                let tr = Rect::from_xywh(text_x, text_y - 10.0, tw, 12.0).unwrap();
                pixmap.fill_rect(tr, &tp, Transform::identity(), None);
            }
        }

        pixmap
    }

    fn draw_text(
        &self,
        pixmap: &mut Pixmap,
        font: &Font,
        text: &str,
        mut cursor_x: f32,
        y: f32,        // baseline
        size: f32,
    ) {
        let pw = pixmap.width() as usize;
        let ph = pixmap.height() as usize;
        let data = pixmap.data_mut();

        for ch in text.chars() {
            let (metrics, coverage) = font.rasterize(ch, size);
            // xmin/ymin are relative to pen position; add to baseline
            let glyph_x = (cursor_x + metrics.xmin as f32) as isize;
            let glyph_y = (y + metrics.ymin as f32) as isize;

            for py in 0..metrics.height {
                for px in 0..metrics.width {
                    let cov = coverage[py * metrics.width + px];
                    if cov == 0 {
                        continue;
                    }
                    let dx = glyph_x + px as isize;
                    let dy = glyph_y + py as isize;
                    if dx < 0 || dy < 0 || dx >= pw as isize || dy >= ph as isize {
                        continue;
                    }
                    let base = ((dy as usize * pw) + dx as usize) * 4;
                    let fg_a = cov as u32;
                    let bg_a = data[base + 3] as u32;

                    let blend = |fg: u32, bg: u32| -> u8 {
                        ((fg * fg_a + bg * bg_a * (255 - fg_a) / 255) / 255) as u8
                    };

                    data[base] = blend(226, data[base] as u32);
                    data[base + 1] = blend(232, data[base + 1] as u32);
                    data[base + 2] = blend(240, data[base + 2] as u32);
                    data[base + 3] = (fg_a + bg_a * (255 - fg_a) / 255).min(255) as u8;
                }
            }

            cursor_x += metrics.advance_width;
        }
    }
}
