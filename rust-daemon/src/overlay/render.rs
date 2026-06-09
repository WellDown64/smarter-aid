use cosmic_text::{
    Attrs, Buffer, FontSystem, Metrics, Shaping, SwashCache, SwashContent, SwashImage,
};
use tiny_skia::{Color, Pixmap};

pub struct Renderer {
    pub width: u32,
    pub height: u32,
    font_system: FontSystem,
    swash_cache: SwashCache,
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
        let font_system = FontSystem::new();
        let swash_cache = SwashCache::new();
        Renderer { width, height, font_system, swash_cache }
    }

    /// Count the number of visual lines after shaping with the given width constraint.
    fn line_count(&mut self, text: &str, max_width: f32) -> usize {
        if text.is_empty() {
            return 0;
        }
        let metrics = Metrics::new(FONT_SIZE, LINE_HEIGHT);
        let mut buffer = Buffer::new(&mut self.font_system, metrics);
        let mut buffer = buffer.borrow_with(&mut self.font_system);
        buffer.set_size(Some(max_width), None);
        buffer.set_text(text, &Attrs::new(), Shaping::Advanced, None);
        buffer.shape_until_scroll(true);
        buffer.layout_runs().count()
    }

    /// Shape text and render glyphs onto pixmap at the given origin.
    fn render_text(
        &mut self,
        pixmap: &mut Pixmap,
        text: &str,
        max_width: f32,
        origin_x: f32,
        origin_y: f32,
    ) {
        if text.is_empty() {
            return;
        }
        let metrics = Metrics::new(FONT_SIZE, LINE_HEIGHT);
        let mut buffer = Buffer::new(&mut self.font_system, metrics);
        let mut buffer = buffer.borrow_with(&mut self.font_system);
        buffer.set_size(Some(max_width), None);
        buffer.set_text(text, &Attrs::new(), Shaping::Advanced, None);
        buffer.shape_until_scroll(true);

        // Collect glyph cache keys and positions first (buffer borrows font_system)
        let mut jobs: Vec<(cosmic_text::CacheKey, i32, i32)> = Vec::new();
        for run in buffer.layout_runs() {
            let baseline_y = origin_y + run.line_y;
            for glyph in run.glyphs {
                let physical = glyph.physical((origin_x, baseline_y), 1.0);
                jobs.push((physical.cache_key, physical.x, physical.y));
            }
        }
        // Drop buffer reference, then rasterize
        drop(buffer);
        for (cache_key, px, py) in jobs {
            let image = self
                .swash_cache
                .get_image_uncached(&mut self.font_system, cache_key);
            if let Some(image) = image {
                blend_glyph(pixmap, &image, px, py);
            }
        }
    }

    pub fn render(&mut self, suggestions: &[(String, String)]) -> RenderResult {
        let pill_w = self.width as f32 - 2.0 * PADDING as f32;
        let max_text_w = pill_w - 2.0 * PILL_PAD;

        // First pass: calculate line counts and total height
        let mut line_counts: Vec<usize> = Vec::with_capacity(suggestions.len().min(3));
        let mut total_h = PADDING;
        for (_id, text) in suggestions.iter().take(3) {
            let n = self.line_count(text, max_text_w);
            line_counts.push(n);
            let block_h = n as f32 * LINE_HEIGHT;
            total_h += (2.0 * PILL_PAD + block_h) as u32 + GAP;
        }

        let h = total_h.max(1);
        let mut pixmap = Pixmap::new(self.width, h).unwrap();
        pixmap.fill(Color::from_rgba8(0, 0, 0, 0));

        // Second pass: render each pill
        let mut y = PADDING as f32;
        for (i, (_id, text)) in suggestions.iter().take(3).enumerate() {
            let n = line_counts[i];
            let block_h = n as f32 * LINE_HEIGHT;
            let pill_h = 2.0 * PILL_PAD + block_h;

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
            let origin_y = y + PILL_PAD;

            self.render_text(&mut pixmap, text, max_text_w, text_x, origin_y);

            y += pill_h + GAP as f32;
        }

        RenderResult { pixmap, needed_height: h }
    }
}

/// Blend a swash glyph image onto the pixmap.
fn blend_glyph(pixmap: &mut Pixmap, image: &SwashImage, x: i32, y: i32) {
    if !matches!(image.content, SwashContent::Mask) {
        return;
    }
    let p = image.placement;
    let px = x + p.left;
    let py = y + p.top;
    let pw = pixmap.width() as i32;
    let ph = pixmap.height() as i32;
    let data = pixmap.data_mut();
    let max_byte = data.len();

    for row in 0..p.height as i32 {
        for col in 0..p.width as i32 {
            let alpha = image.data[(row as usize * p.width as usize) + col as usize] as u32;
            if alpha == 0 {
                continue;
            }
            let dx = px + col;
            let dy = py + row;
            if dx < 0 || dy < 0 || dx >= pw || dy >= ph {
                continue;
            }
            let base = ((dy as usize * pw as usize) + dx as usize) * 4;
            if base + 3 >= max_byte {
                continue;
            }
            let bg_a = data[base + 3] as u32;
            data[base] = blend(235, data[base] as u32, alpha, bg_a);
            data[base + 1] = blend(240, data[base + 1] as u32, alpha, bg_a);
            data[base + 2] = blend(250, data[base + 2] as u32, alpha, bg_a);
            data[base + 3] = (alpha + bg_a * (255 - alpha) / 255).min(255) as u8;
        }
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
