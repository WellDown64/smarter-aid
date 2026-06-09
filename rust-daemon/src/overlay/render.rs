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
        let candidates: &[&str] = &[
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/wenquanyi/wqy-zenhei/wqy-zenhei.ttc",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/adobe-source-han-sans/SourceHanSansSC-Regular.otf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/dejavu/DejaVuSans.ttf",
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

        let pill_h = 32.0;
        let padding_x = 8.0;
        let padding_y = 6.0;
        let corner_r = 10.0;

        for (i, (_id, text)) in suggestions.iter().take(3).enumerate() {
            let y = padding_y + (i as f32) * (pill_h + 4.0);
            let bg_x = padding_x;
            let bg_w = self.width as f32 - 2.0 * padding_x;

            // Frosted-glass pill background
            let mut bg_paint = Paint::default();
            bg_paint.set_color_rgba8(18, 18, 32, 200);
            draw_rounded_rect(
                &mut pixmap,
                bg_x, y, bg_w, pill_h, corner_r,
                18, 18, 32, 200,
            );

            // Text
            let text_x = bg_x + 14.0;
            let text_y = y + 22.0;
            let max_text_w = bg_w - 28.0;

            if let Some(font) = &self.font {
                let clipped = clip_text(font, text, max_text_w, 13.0);
                self.draw_text(&mut pixmap, font, &clipped, text_x, text_y, 13.0);
            } else {
                // placeholder
                let tw = (text.len() as f32 * 7.0).min(max_text_w);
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
        let max_x = (pw * 4) as isize;

        for ch in text.chars() {
            let (metrics, coverage) = font.rasterize(ch, size);
            let glyph_x = (cursor_x + metrics.xmin as f32) as isize;
            let glyph_y = (y + metrics.ymin as f32) as isize;

            for py in 0..metrics.height {
                for px in 0..metrics.width {
                    let cov = coverage[py * metrics.width + px];
                    if cov == 0 { continue; }
                    let dx = glyph_x + px as isize;
                    let dy = glyph_y + py as isize;
                    if dx < 0 || dy < 0 || dx >= pw as isize || dy >= ph as isize { continue; }
                    let base = ((dy as usize * pw) + dx as usize) * 4;
                    if base + 3 >= max_x as usize { continue; }

                    let fg_a = cov as u32;
                    let bg_a = data[base + 3] as u32;
                    let blend = |fg: u32, bg: u32| -> u8 {
                        ((fg * fg_a + bg * bg_a * (255 - fg_a) / 255) / 255) as u8
                    };
                    data[base] = blend(220, data[base] as u32);
                    data[base + 1] = blend(230, data[base + 1] as u32);
                    data[base + 2] = blend(245, data[base + 2] as u32);
                    data[base + 3] = (fg_a + bg_a * (255 - fg_a) / 255).min(255) as u8;
                }
            }
            cursor_x += metrics.advance_width;
        }
    }
}

/// Clip text to fit within max_width pixels, appending "…" if truncated.
fn clip_text(font: &Font, text: &str, max_width: f32, size: f32) -> String {
    let mut width = 0.0f32;
    for (i, ch) in text.char_indices() {
        let (metrics, _) = font.rasterize(ch, size);
        width += metrics.advance_width;
        if width > max_width {
            if i > 0 {
                return format!("{}…", &text[..i]);
            }
            return text[..text.chars().next().unwrap().len_utf8()].to_string() + "…";
        }
    }
    text.to_string()
}

/// Draw a rounded rectangle by filling the interior and clipping corners.
fn draw_rounded_rect(
    pixmap: &mut Pixmap,
    x: f32, y: f32, w: f32, h: f32, r: f32,
    cr: u8, cg: u8, cb: u8, ca: u8,
) {
    let ph = pixmap.height() as isize;
    let pw = pixmap.width() as usize;
    let data = pixmap.data_mut();
    let ix = x as isize;
    let iy = y as isize;
    let ih = h as isize;
    let iw = w as isize;
    let ir = r as isize;

    for dy in 0..ih as usize {
        for dx in 0..iw as usize {
            // Corner clipping
            let cx = if dx < ir as usize { ir - dx as isize } else if dx >= (iw - ir) as usize { dx as isize - (iw - ir) + 1 } else { 1 };
            let cy = if dy < ir as usize { ir - dy as isize } else if dy >= (ih - ir) as usize { dy as isize - (ih - ir) + 1 } else { 1 };
            if cx * cx + cy * cy > ir * ir {
                continue; // outside rounded corner
            }

            let px = ix + dx as isize;
            let py = iy + dy as isize;
            if px < 0 || py < 0 || px >= pw as isize || py >= ph { continue; }
            let base = ((py as usize * pw) + px as usize) * 4;
            let bg_a = data[base + 3] as u32;
            let fg_a = ca as u32;
            let blend = |fg: u32, bg: u32| -> u8 {
                ((fg * fg_a + bg * bg_a * (255 - fg_a) / 255) / 255) as u8
            };
            data[base] = blend(cr as u32, data[base] as u32);
            data[base + 1] = blend(cg as u32, data[base + 1] as u32);
            data[base + 2] = blend(cb as u32, data[base + 2] as u32);
            data[base + 3] = (fg_a + bg_a * (255 - fg_a) / 255).min(255) as u8;
        }
    }
}
