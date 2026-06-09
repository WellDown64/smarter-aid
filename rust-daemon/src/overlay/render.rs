use fontdue::{Font, FontSettings};
use tiny_skia::{Color, Pixmap};

pub struct Renderer {
    pub width: u32,
    pub height: u32,
    cjk_font: Option<Font>,
    latin_font: Option<Font>,
    /// Max distance glyphs extend above the baseline (in pixmap pixels).
    above: f32,
    /// Max distance glyphs extend below the baseline.
    below: f32,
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

impl Renderer {
    pub fn new(width: u32, height: u32) -> Self {
        let (cjk, latin) = Self::load_fonts();
        let (above, below) = Self::measure_glyph_extents(cjk.as_ref(), latin.as_ref());
        log::info!("Glyph extents: above={above:.1}, below={below:.1}");
        Renderer { width, height, cjk_font: cjk, latin_font: latin, above, below }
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
        let cjk = Self::try_load(cjk_candidates);
        let latin = Self::try_load(latin_candidates);
        if cjk.is_some() { log::info!("Loaded CJK font"); }
        if latin.is_some() { log::info!("Loaded Latin font"); }
        if cjk.is_none() && latin.is_none() { log::warn!("No fonts found"); }
        (cjk, latin)
    }

    /// Measure actual glyph bounding-box extents relative to baseline.
    fn measure_glyph_extents(cjk: Option<&Font>, latin: Option<&Font>) -> (f32, f32) {
        let probe = ['A', 'M', 'W', 'a', 'g', 'y', '0', '.', ',', '!', '中', '文', '！', '，', '。'];
        let mut max_above = 0.0f32;
        let mut max_below = 0.0f32;
        for font_opt in [cjk, latin].iter() {
            let font = match font_opt {
                Some(f) => f,
                None => continue,
            };
            for ch in &probe {
                let (m, cov) = font.rasterize(*ch, FONT_SIZE);
                if cov.iter().all(|&x| x == 0) { continue; }
                let above = (-m.ymin) as f32;
                let below = m.height as f32 - above;
                max_above = max_above.max(above);
                max_below = max_below.max(below);
            }
        }
        (max_above, max_below)
    }

    fn try_load(candidates: &[&str]) -> Option<Font> {
        for raw in candidates {
            let path = shellexpand::tilde(raw);
            if let Ok(bytes) = std::fs::read(path.as_ref()) {
                if let Ok(font) = Font::from_bytes(bytes, FontSettings::default()) {
                    log::info!("Loaded font: {}", raw);
                    return Some(font);
                }
            }
        }
        None
    }

    pub fn resolve_font(&self, ch: char) -> &Font {
        let preferred = if ch.is_ascii_alphanumeric() || ch.is_ascii_punctuation() || ch == ' ' {
            self.latin_font.as_ref().or(self.cjk_font.as_ref())
        } else {
            self.cjk_font.as_ref().or(self.latin_font.as_ref())
        };
        preferred.expect("no font loaded")
    }

    fn wrap_text(&self, text: &str, max_width: f32) -> Vec<(String, f32)> {
        let mut lines: Vec<(String, f32)> = Vec::new();
        let mut current = String::new();
        let mut current_w = 0.0f32;

        for ch in text.chars() {
            let font = self.resolve_font(ch);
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

        // Text block height per line: the glyph bounding box = above + below.
        // Multi-line: first line's above + last line's below + (n-1)*LINE_HEIGHT in between.
        // Use LINE_HEIGHT for inter-line spacing (it's larger than above+below for breathing room).
        let mut total_h = PADDING;
        for (_id, text) in suggestions.iter().take(3) {
            let n = self.wrap_text(text, max_text_w).len();
            let block_h = if n == 0 {
                0.0
            } else {
                self.above + self.below + (n - 1) as f32 * LINE_HEIGHT
            };
            total_h += (2.0 * PILL_PAD + block_h) as u32 + GAP;
        }

        let h = total_h.max(1);
        let mut pixmap = Pixmap::new(self.width, h).unwrap();
        pixmap.fill(Color::from_rgba8(0, 0, 0, 0));

        let mut y = PADDING as f32;
        for (_id, text) in suggestions.iter().take(3) {
            let lines = self.wrap_text(text, max_text_w);
            let n = lines.len();
            let block_h = if n == 0 {
                0.0
            } else {
                self.above + self.below + (n - 1) as f32 * LINE_HEIGHT
            };
            let pill_h = 2.0 * PILL_PAD + block_h;

            // 1px border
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
            // Baseline: pill top + PILL_PAD + above (leaves PILL_PAD space above tallest glyph)
            let mut line_y = y + PILL_PAD + self.above;

            for (line, _) in &lines {
                draw_text(&mut pixmap, self, line, text_x, line_y, FONT_SIZE);
                line_y += LINE_HEIGHT;
            }

            y += pill_h + GAP as f32;
        }

        RenderResult { pixmap, needed_height: h }
    }
}

fn draw_text(pixmap: &mut Pixmap, renderer: &Renderer, text: &str, mut cursor_x: f32, y: f32, size: f32) {
    let pw = pixmap.width() as usize;
    let ph = pixmap.height() as usize;
    let data = pixmap.data_mut();
    let max_byte = data.len();

    for ch in text.chars() {
        if cursor_x as usize >= pw { break; }
        let font = renderer.resolve_font(ch);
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
