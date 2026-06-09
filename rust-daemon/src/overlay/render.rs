use fontdue::{Font, FontSettings};
use tiny_skia::{Color, Pixmap};

pub struct Renderer {
    pub width: u32,
    pub height: u32,
    cjk_font: Option<Font>,
    latin_font: Option<Font>,
}

pub struct RenderResult {
    pub pixmap: Pixmap,
    pub needed_height: u32,
}

const FONT_SIZE: f32 = 13.0;
const LINE_HEIGHT: f32 = 18.0;
const PADDING: u32 = 10;
const GAP: u32 = 6;
const PILL_PAD_Y: f32 = 10.0; // vertical padding inside pill

impl Renderer {
    pub fn new(width: u32, height: u32) -> Self {
        let (cjk, latin) = Self::load_fonts();
        Renderer { width, height, cjk_font: cjk, latin_font: latin }
    }

    fn load_fonts() -> (Option<Font>, Option<Font>) {
        let cjk_candidates: &[&str] = &[
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/wenquanyi/wqy-zenhei/wqy-zenhei.ttc",
        ];
        let latin_candidates: &[&str] = &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        ];
        let cjk = cjk_candidates.iter().find_map(|raw| {
            let path = shellexpand::tilde(raw);
            std::fs::read(path.as_ref()).ok().and_then(|bytes| {
                Font::from_bytes(bytes, FontSettings::default()).ok()
            })
        });
        let latin = latin_candidates.iter().find_map(|raw| {
            let path = shellexpand::tilde(raw);
            std::fs::read(path.as_ref()).ok().and_then(|bytes| {
                Font::from_bytes(bytes, FontSettings::default()).ok()
            })
        });
        if cjk.is_some() { log::info!("Loaded CJK font"); }
        if latin.is_some() { log::info!("Loaded Latin font"); }
        if cjk.is_none() && latin.is_none() { log::warn!("No fonts found"); }
        (cjk, latin)
    }

    fn font_for(&self, ch: char) -> &Option<Font> {
        if ch.is_ascii_alphanumeric() || ch.is_ascii_punctuation() || ch == ' ' {
            if self.latin_font.is_some() { &self.latin_font } else { &self.cjk_font }
        } else {
            if self.cjk_font.is_some() { &self.cjk_font } else { &self.latin_font }
        }
    }

    /// Measure the pixel width of a text string using the appropriate fonts.
    fn measure_width(&self, text: &str) -> f32 {
        let mut width = 0.0f32;
        for ch in text.chars() {
            let font = match self.font_for(ch) {
                Some(f) => f, None => continue,
            };
            let (metrics, _) = font.rasterize(ch, FONT_SIZE);
            width += metrics.advance_width;
        }
        width
    }

    /// Wrap text into lines that fit within max_width. Returns list of (line_text, line_width).
    fn wrap_text(&self, text: &str, max_width: f32) -> Vec<(String, f32)> {
        let mut lines: Vec<(String, f32)> = Vec::new();
        let mut current = String::new();
        let mut current_w = 0.0f32;

        for ch in text.chars() {
            let font = match self.font_for(ch) {
                Some(f) => f, None => continue,
            };
            let (metrics, _) = font.rasterize(ch, FONT_SIZE);
            let ch_w = metrics.advance_width;

            if current_w + ch_w > max_width && !current.is_empty() {
                lines.push((current.clone(), current_w));
                current.clear();
                current_w = 0.0;
            }
            current.push(ch);
            current_w += ch_w;
        }
        if !current.is_empty() {
            lines.push((current, current_w));
        }

        if lines.is_empty() {
            lines.push((String::new(), 0.0));
        }
        lines
    }

    pub fn render(&self, suggestions: &[(String, String)]) -> RenderResult {
        let max_text_w = self.width as f32 - 2.0 * PADDING as f32 - 32.0; // inset from pill edges

        // First pass: calculate total height
        let mut total_h = PADDING;
        for (text, num_lines) in suggestions.iter().take(3).map(|(_, t)| {
            let lines = self.wrap_text(t, max_text_w);
            (t.clone(), lines.len() as u32)
        }) {
            total_h += PILL_PAD_Y as u32 * 2 + num_lines * LINE_HEIGHT as u32 + GAP;
        }

        let h = total_h.max(1);
        let mut pixmap = Pixmap::new(self.width, h).unwrap();
        pixmap.fill(Color::from_rgba8(0, 0, 0, 0));

        // Second pass: render each pill
        let mut y = PADDING as f32;
        for (_id, text) in suggestions.iter().take(3) {
            let lines = self.wrap_text(text, max_text_w);
            let pill_h = PILL_PAD_Y * 2.0 + lines.len() as f32 * LINE_HEIGHT;

            draw_rounded_rect(
                &mut pixmap,
                PADDING as f32, y, self.width as f32 - 2.0 * PADDING as f32,
                pill_h, 10.0,
                18, 18, 32, 200,
            );

            let text_x = PADDING as f32 + 16.0;
            let mut line_y = y + PILL_PAD_Y + LINE_HEIGHT;

            for (line, _) in &lines {
                draw_mixed_text(&mut pixmap, self, line, text_x, line_y, FONT_SIZE);
                line_y += LINE_HEIGHT;
            }

            y += pill_h + GAP as f32;
        }

        RenderResult { pixmap, needed_height: h }
    }
}

fn draw_mixed_text(pixmap: &mut Pixmap, renderer: &Renderer, text: &str, mut cursor_x: f32, y: f32, size: f32) {
    let pw = pixmap.width() as usize;
    let ph = pixmap.height() as usize;
    let data = pixmap.data_mut();
    let max_byte = data.len();

    for ch in text.chars() {
        if cursor_x as usize >= pw { break; }

        let font = match renderer.font_for(ch) {
            Some(f) => f, None => continue,
        };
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
                data[base] = blend(226, data[base] as u32, fg_a, bg_a);
                data[base + 1] = blend(232, data[base + 1] as u32, fg_a, bg_a);
                data[base + 2] = blend(240, data[base + 2] as u32, fg_a, bg_a);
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
    let ix = x as isize; let iy = y as isize;
    let ih = h as isize; let iw = w as isize;
    let ir = r as isize;

    for dy in 0..ih as usize {
        for dx in 0..iw as usize {
            let cx = if dx < ir as usize { ir - dx as isize } else if dx >= (iw - ir) as usize { dx as isize - (iw - ir) + 1 } else { 1 };
            let cy = if dy < ir as usize { ir - dy as isize } else if dy >= (ih - ir) as usize { dy as isize - (ih - ir) + 1 } else { 1 };
            if cx * cx + cy * cy > ir * ir { continue; }
            let px = ix + dx as isize; let py = iy + dy as isize;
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
