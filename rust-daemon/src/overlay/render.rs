use cosmic_text::{Attrs, Buffer, FontSystem, Metrics, Shaping, SwashCache};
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

    fn shape_and_measure(
        &mut self,
        text: &str,
        max_width: f32,
    ) -> (f32, Buffer) {
        if text.is_empty() {
            return (0.0, Buffer::new(&mut self.font_system, Metrics::new(FONT_SIZE, LINE_HEIGHT)));
        }
        let metrics = Metrics::new(FONT_SIZE, LINE_HEIGHT);
        let mut buffer = Buffer::new(&mut self.font_system, metrics);
        buffer.set_size(Some(max_width), None);
        buffer.set_text(text, &Attrs::new(), Shaping::Advanced, None);
        buffer.shape_until_scroll(&mut self.font_system, true);

        let mut total_h = 0.0f32;
        for run in buffer.layout_runs() {
            let bottom = run.line_y + run.line_height;
            if bottom > total_h {
                total_h = bottom;
            }
        }
        (total_h, buffer)
    }

    pub fn render(&mut self, suggestions: &[(String, String)]) -> RenderResult {
        let pill_w = self.width as f32 - 2.0 * PADDING as f32;
        let max_text_w = pill_w - 2.0 * PILL_PAD;

        let mut shaped: Vec<(f32, Buffer)> = Vec::new();
        let mut total_h = PADDING as f32;
        for (_id, text) in suggestions.iter().take(3) {
            let (text_h, buffer) = self.shape_and_measure(text, max_text_w);
            let pill_h = 2.0 * PILL_PAD + text_h;
            shaped.push((pill_h, buffer));
            total_h += pill_h + GAP as f32;
        }

        let h = (total_h as u32).max(1);
        let mut pixmap = Pixmap::new(self.width, h).unwrap();
        pixmap.fill(Color::from_rgba8(0, 0, 0, 0));

        let mut y = PADDING as f32;
        for (pill_h, buffer) in &mut shaped {
            // 1px border
            draw_rounded_rect(
                &mut pixmap,
                PADDING as f32, y, pill_w, *pill_h, 14.0,
                255, 255, 255, 15,
            );
            // Pill fill
            draw_rounded_rect(
                &mut pixmap,
                PADDING as f32 + 1.0, y + 1.0, pill_w - 2.0, *pill_h - 2.0, 13.0,
                15, 15, 28, 217,
            );

            let ox = (PADDING as f32 + PILL_PAD) as i32;
            let oy = (y + PILL_PAD) as i32;
            buffer.draw(
                &mut self.font_system,
                &mut self.swash_cache,
                cosmic_text::Color::rgb(235, 240, 250),
                |gx, gy, _w, _h, color| {
                    let px = ox + gx;
                    let py = oy + gy;
                    blend_pixel(&mut pixmap, px, py, color);
                },
            );

            y += *pill_h + GAP as f32;
        }

        RenderResult { pixmap, needed_height: h }
    }
}

fn blend_pixel(pixmap: &mut Pixmap, x: i32, y: i32, color: cosmic_text::Color) {
    let fg_a = color.a() as u32;
    if fg_a == 0 {
        return;
    }
    if x < 0 || y < 0 {
        return;
    }
    let ux = x as u32;
    let uy = y as u32;
    if ux >= pixmap.width() || uy >= pixmap.height() {
        return;
    }
    let stride = pixmap.width() as usize;
    let data = pixmap.data_mut();
    let base = (uy as usize * stride + ux as usize) * 4;
    if base + 3 >= data.len() {
        return;
    }
    let bg_a = data[base + 3] as u32;
    data[base] = blend(color.r() as u32, data[base] as u32, fg_a, bg_a);
    data[base + 1] = blend(color.g() as u32, data[base + 1] as u32, fg_a, bg_a);
    data[base + 2] = blend(color.b() as u32, data[base + 2] as u32, fg_a, bg_a);
    data[base + 3] = (fg_a + bg_a * (255 - fg_a) / 255).min(255) as u8;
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
