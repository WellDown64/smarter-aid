use fontdue::{Font, FontSettings};
use tiny_skia::{Color, Pixmap};

pub struct Renderer {
    pub width: u32,
    pub height: u32,
    font: Option<Font>,
}

pub struct RenderResult {
    pub pixmap: Pixmap,
    pub needed_height: u32,
}

const FONT_SIZE: f32 = 18.0;
const LINE_HEIGHT: f32 = 26.0;
const PADDING: u32 = 16;
const GAP: u32 = 10;
const PILL_PAD: f32 = 16.0;
/// Baseline distance from line top, as fraction of LINE_HEIGHT.
/// CJK glyphs at 18px sit with most of the body below the baseline (ymin ≈ -2),
/// so the baseline is positioned lower in the line to visually center text.
const BASELINE_FRAC: f32 = 0.85;

impl Renderer {
    pub fn new(width: u32, height: u32) -> Self {
        let font = Self::load_font();
        Renderer { width, height, font }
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
                if let Ok(font) = Font::from_bytes(bytes, FontSettings::default()) {
                    log::info!("Loaded font: {}", raw);
                    return Some(font);
                }
            }
        }
        log::warn!("No system font found");
        None
    }

    fn font(&self) -> &Font {
        self.font.as_ref().expect("no font loaded")
    }

    fn wrap_text(&self, text: &str, max_width: f32) -> Vec<(String, f32)> {
        let font = self.font();
        let mut lines: Vec<(String, f32)> = Vec::new();
        let mut current = String::new();
        let mut current_w = 0.0f32;

        for ch in text.chars() {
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
        let pill_w = self.width as f32 - 2.0 * PADDING as f32;
        let max_text_w = pill_w - 2.0 * PILL_PAD;

        // Pill height = 2*PILL_PAD + n_lines * LINE_HEIGHT
        let mut total_h = PADDING;
        for (_id, text) in suggestions.iter().take(3) {
            let n = self.wrap_text(text, max_text_w).len() as u32;
            total_h += (2.0 * PILL_PAD) as u32 + n * LINE_HEIGHT as u32 + GAP;
        }

        let h = total_h.max(1);
        let mut pixmap = Pixmap::new(self.width, h).unwrap();
        pixmap.fill(Color::from_rgba8(0, 0, 0, 0));

        let mut y = PADDING as f32;
        for (_id, text) in suggestions.iter().take(3) {
            let lines = self.wrap_text(text, max_text_w);
            let n = lines.len();
            let pill_h = 2.0 * PILL_PAD + n as f32 * LINE_HEIGHT;

            // 1px subtle border
            draw_rounded_rect(
                &mut pixmap,
                PADDING as f32, y, pill_w, pill_h, 14.0,
                255, 255, 255, 15,
            );
            // Pill fill
            draw_rounded_rect(
                &mut pixmap,
                PADDING as f32 + 1.0, y + 1.0, pill_w - 2.0, pill_h - 2.0, 13.0,
                15, 15, 28, 217,
            );

            let text_x = PADDING as f32 + PILL_PAD;
            // Baseline sits at BASELINE_FRAC of LINE_HEIGHT from the line top
            let mut line_y = y + PILL_PAD + BASELINE_FRAC * LINE_HEIGHT;

            for (line, _) in &lines {
                draw_text(&mut pixmap, self.font(), line, text_x, line_y, FONT_SIZE);
                line_y += LINE_HEIGHT;
            }

            y += pill_h + GAP as f32;
        }

        RenderResult { pixmap, needed_height: h }
    }
}

fn draw_text(pixmap: &mut Pixmap, font: &Font, text: &str, mut cursor_x: f32, y: f32, size: f32) {
    let pw = pixmap.width() as usize;
    let ph = pixmap.height() as usize;
    let data = pixmap.data_mut();
    let max_byte = data.len();

    for ch in text.chars() {
        if cursor_x as usize >= pw { break; }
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
                data[base] = blend(235, data[base] as u32, fg_a, bg_a);
                data[base + 1] = blend(240, data[base + 1] as u32, fg_a, bg_a);
                data[base + 2] = blend(250, data[base + 2] as u32, fg_a, bg_a);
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
