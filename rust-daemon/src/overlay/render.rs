use fontdue::{Font, FontSettings};
use tiny_skia::{Color, Pixmap};

pub struct Renderer {
    pub width: u32,
    pub height: u32,
    font: Option<Font>,
}

/// Result of rendering: the pixmap and the suggested height for the surface.
pub struct RenderResult {
    pub pixmap: Pixmap,
    pub needed_height: u32,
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
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        ];
        for raw in candidates {
            let path = shellexpand::tilde(raw);
            if let Ok(bytes) = std::fs::read(path.as_ref()) {
                let settings = FontSettings {
                    collection_index: 0,
                    ..Default::default()
                };
                if let Ok(font) = Font::from_bytes(bytes, settings) {
                    log::info!("Loaded font: {}", raw);
                    return Some(font);
                }
            }
        }
        log::warn!("No system font found");
        None
    }

    /// Render suggestions. Returns the pixmap and the needed height
    /// (caller should resize surface to match).
    pub fn render(&self, suggestions: &[(String, String)]) -> RenderResult {
        let count = suggestions.len().min(3) as u32;
        let pill_h = 32u32;
        let gap = 4u32;
        let padding = 8u32;
        let needed = if count > 0 {
            padding * 2 + count * pill_h + (count - 1) * gap
        } else {
            self.height
        };

        let h = needed.max(1);
        let mut pixmap = Pixmap::new(self.width, h).unwrap();
        pixmap.fill(Color::from_rgba8(0, 0, 0, 0));

        for (i, (_id, text)) in suggestions.iter().take(3).enumerate() {
            let y = padding as f32 + (i as f32) * ((pill_h + gap) as f32);
            let bg_w = self.width as f32 - 2.0 * padding as f32;

            // Frosted-glass rounded pill
            draw_rounded_rect(
                &mut pixmap,
                padding as f32, y, bg_w, pill_h as f32, 10.0,
                18, 18, 32, 200,
            );

            // Truncate long text at char boundary (CJK chars are 3 bytes)
            let max_chars = 50;
            let display_text: String = text.chars().take(max_chars).collect();
            let display_text = if text.chars().count() > max_chars {
                format!("{}…", display_text)
            } else {
                display_text
            };

            let text_x = padding as f32 + 14.0;
            let text_y = y + 22.0;

            if let Some(font) = &self.font {
                draw_text(&mut pixmap, font, &display_text, text_x, text_y, 13.0);
            }
        }

        RenderResult {
            pixmap,
            needed_height: h,
        }
    }
}

fn draw_text(pixmap: &mut Pixmap, font: &Font, text: &str, mut cursor_x: f32, y: f32, size: f32) {
    let pw = pixmap.width() as usize;
    let ph = pixmap.height() as usize;
    let data = pixmap.data_mut();
    let max_byte = data.len();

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
                if base + 3 >= max_byte { continue; }

                let fg_a = cov as u32;
                let bg_a = data[base + 3] as u32;
                data[base] = blend(220, data[base] as u32, fg_a, bg_a);
                data[base + 1] = blend(230, data[base + 1] as u32, fg_a, bg_a);
                data[base + 2] = blend(245, data[base + 2] as u32, fg_a, bg_a);
                data[base + 3] = (fg_a + bg_a * (255 - fg_a) / 255).min(255) as u8;
            }
        }
        cursor_x += metrics.advance_width;
    }
}

fn blend(fg: u32, bg: u32, fg_a: u32, bg_a: u32) -> u8 {
    ((fg * fg_a + bg * bg_a * (255 - fg_a) / 255) / 255) as u8
}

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
            let cx = if dx < ir as usize { ir - dx as isize }
                else if dx >= (iw - ir) as usize { dx as isize - (iw - ir) + 1 }
                else { 1 };
            let cy = if dy < ir as usize { ir - dy as isize }
                else if dy >= (ih - ir) as usize { dy as isize - (ih - ir) + 1 }
                else { 1 };
            if cx * cx + cy * cy > ir * ir { continue; }

            let px = ix + dx as isize;
            let py = iy + dy as isize;
            if px < 0 || py < 0 || px >= pw as isize || py >= ph { continue; }
            let base = ((py as usize * pw) + px as usize) * 4;
            let bg_a = data[base + 3] as u32;
            let fg_a = ca as u32;
            data[base] = blend(cr as u32, data[base] as u32, fg_a, bg_a);
            data[base + 1] = blend(cg as u32, data[base + 1] as u32, fg_a, bg_a);
            data[base + 2] = blend(cb as u32, data[base + 2] as u32, fg_a, bg_a);
            data[base + 3] = (fg_a + bg_a * (255 - fg_a) / 255).min(255) as u8;
        }
    }
}
