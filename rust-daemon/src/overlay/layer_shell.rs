use std::os::fd::AsFd;
use std::os::unix::io::AsRawFd;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

use memmap2::MmapMut;
use tempfile::tempfile;
use wayland_client::{
    delegate_noop,
    protocol::{
        wl_buffer, wl_compositor, wl_registry, wl_shm, wl_shm_pool, wl_surface,
    },
    Connection, Dispatch, EventQueue, QueueHandle,
};
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1, zwlr_layer_surface_v1,
};

use crate::config::DaemonConfig;
use crate::overlay::render::Renderer;

// ── HudState (shared between tokio main loop and Wayland thread) ───────────

pub struct HudState {
    pub suggestions: Vec<(String, String)>,
    pub version: u64,
    pub last_update: Instant,
}

impl HudState {
    pub fn new() -> Self {
        HudState {
            suggestions: Vec::new(),
            version: 0,
            last_update: Instant::now(),
        }
    }
}

// ── Hud (public API) ───────────────────────────────────────────────────────

pub struct Hud {
    state: Arc<Mutex<HudState>>,
    running: Arc<AtomicBool>,
    renderer: Arc<Mutex<Renderer>>,
}

impl Hud {
    /// Create a Hud and spawn the Wayland rendering thread.
    /// Falls back to headless mode if no compositor is available.
    pub fn new(config: &DaemonConfig) -> Self {
        let state = Arc::new(Mutex::new(HudState::new()));
        let running = Arc::new(AtomicBool::new(true));
        let renderer = Arc::new(Mutex::new(Renderer::new(800, 130)));

        let state_c = state.clone();
        let running_c = running.clone();
        let renderer_c = renderer.clone();
        let config_c = config.clone();

        thread::Builder::new()
            .name("wayland-hud".into())
            .spawn(move || {
                if let Err(e) = wayland_thread(state_c, running_c, renderer_c, &config_c) {
                    log::warn!("Wayland HUD thread exited: {e}");
                }
            })
            .expect("spawn Wayland thread");

        Hud {
            state,
            running,
            renderer,
        }
    }

    /// Headless constructor for unit tests — no Wayland thread.
    pub fn new_headless() -> Self {
        Hud {
            state: Arc::new(Mutex::new(HudState::new())),
            running: Arc::new(AtomicBool::new(false)),
            renderer: Arc::new(Mutex::new(Renderer::new(400, 300))),
        }
    }

    pub fn state_handle(&self) -> Arc<Mutex<HudState>> {
        self.state.clone()
    }

    pub fn update_suggestions(&self, texts: Vec<(String, String)>) {
        let mut s = self.state.lock().unwrap();
        s.suggestions = texts;
        s.version += 1;
        s.last_update = Instant::now();
    }

    pub fn show_pause_indicator(&self) {
        let mut s = self.state.lock().unwrap();
        s.suggestions = vec![("pause".into(), "Paused".into())];
        s.version += 1;
        s.last_update = Instant::now();
    }

    pub fn clear(&self) {
        let mut s = self.state.lock().unwrap();
        s.suggestions.clear();
        s.version += 1;
    }

    pub fn shutdown(&self) {
        self.running.store(false, Ordering::Relaxed);
    }
}

// ── WlState — Wayland dispatch state ───────────────────────────────────────

struct WlState {
    compositor: Option<wl_compositor::WlCompositor>,
    shm: Option<wl_shm::WlShm>,
    layer_shell: Option<zwlr_layer_shell_v1::ZwlrLayerShellV1>,
    surface: Option<wl_surface::WlSurface>,
    layer_surface: Option<zwlr_layer_surface_v1::ZwlrLayerSurfaceV1>,
    pool: Option<wl_shm_pool::WlShmPool>,
    buffer: Option<wl_buffer::WlBuffer>,
    mmap: Option<MmapMut>,
    configured: bool,
    surface_width: u32,
    surface_height: u32,
    last_render_version: u64,
}

impl WlState {
    fn empty() -> Self {
        WlState {
            compositor: None,
            shm: None,
            layer_shell: None,
            surface: None,
            layer_surface: None,
            pool: None,
            buffer: None,
            mmap: None,
            configured: false,
            surface_width: 800,
            surface_height: 130,
            last_render_version: 0,
        }
    }
}

// ── Wayland Dispatch implementations ───────────────────────────────────────

impl Dispatch<wl_registry::WlRegistry, ()> for WlState {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _data: &(),
        _conn: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name, interface, version, ..
        } = event
        {
            match interface.as_str() {
                "wl_compositor" => {
                    let c = registry.bind::<wl_compositor::WlCompositor, _, _>(
                        name,
                        version.min(5),
                        qh,
                        (),
                    );
                    state.compositor = Some(c);
                }
                "wl_shm" => {
                    let s = registry.bind::<wl_shm::WlShm, _, _>(name, 1, qh, ());
                    state.shm = Some(s);
                }
                "zwlr_layer_shell_v1" => {
                    let s = registry.bind::<zwlr_layer_shell_v1::ZwlrLayerShellV1, _, _>(
                        name,
                        version.min(4),
                        qh,
                        (),
                    );
                    state.layer_shell = Some(s);
                }
                _ => {}
            }
        }
    }
}

delegate_noop!(WlState: ignore wl_compositor::WlCompositor);
delegate_noop!(WlState: ignore wl_surface::WlSurface);
delegate_noop!(WlState: ignore wl_shm::WlShm);
delegate_noop!(WlState: ignore wl_shm_pool::WlShmPool);
delegate_noop!(WlState: ignore wl_buffer::WlBuffer);
delegate_noop!(WlState: ignore zwlr_layer_shell_v1::ZwlrLayerShellV1);

impl Dispatch<zwlr_layer_surface_v1::ZwlrLayerSurfaceV1, ()> for WlState {
    fn event(
        state: &mut Self,
        layer_surface: &zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
        event: zwlr_layer_surface_v1::Event,
        _data: &(),
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
    ) {
        match event {
            zwlr_layer_surface_v1::Event::Configure {
                serial,
                width,
                height,
            } => {
                layer_surface.ack_configure(serial);
                if width > 0 && height > 0 {
                    state.surface_width = width as u32;
                    state.surface_height = height as u32;
                }
                state.configured = true;
            }
            zwlr_layer_surface_v1::Event::Closed => {
                state.configured = false;
            }
            _ => {}
        }
    }
}

// ── Wayland thread main function ───────────────────────────────────────────

fn wayland_thread(
    hud_state: Arc<Mutex<HudState>>,
    running: Arc<AtomicBool>,
    renderer: Arc<Mutex<Renderer>>,
    config: &DaemonConfig,
) -> anyhow::Result<()> {
    let conn = Connection::connect_to_env()?;
    let mut event_queue: EventQueue<WlState> = conn.new_event_queue();
    let qh = event_queue.handle();
    conn.display().get_registry(&qh, ());

    let mut wl = WlState::empty();
    event_queue.roundtrip(&mut wl)?;

    let compositor = wl
        .compositor
        .clone()
        .ok_or_else(|| anyhow::anyhow!("wl_compositor not available"))?;
    let shm = wl
        .shm
        .clone()
        .ok_or_else(|| anyhow::anyhow!("wl_shm not available"))?;
    let layer_shell = wl
        .layer_shell
        .clone()
        .ok_or_else(|| anyhow::anyhow!("zwlr_layer_shell_v1 not available"))?;

    // Create surface + layer surface
    let surface = compositor.create_surface(&qh, ());
    let layer_surface = layer_shell.get_layer_surface(
        &surface,
        None,
        zwlr_layer_shell_v1::Layer::Overlay,
        "smarteraidd-hud".to_string(),
        &qh,
        (),
    );

    layer_surface.set_size(800, 130);
    layer_surface.set_anchor(
        zwlr_layer_surface_v1::Anchor::Bottom | zwlr_layer_surface_v1::Anchor::Right,
    );
    layer_surface.set_margin(0, 16, 16, 0);
    layer_surface.set_exclusive_zone(-1);
    layer_surface
        .set_keyboard_interactivity(zwlr_layer_surface_v1::KeyboardInteractivity::None);

    // Initial commit (no buffer) to trigger configure
    surface.commit();

    wl.surface = Some(surface);
    wl.layer_surface = Some(layer_surface);

    // Roundtrip: flush the initial commit and wait for configure event
    event_queue.roundtrip(&mut wl)?;

    log::info!("Wayland HUD surface created");

    // Event loop
    while running.load(Ordering::Relaxed) {
        let _ = event_queue.flush();

        // Always check for new content — NOT gated by configured.
        // Gating on configured creates a deadlock: after an unmap
        // (empty suggestions or TTL), configured is false, so the
        // render path is skipped, so we never attach a buffer that
        // would trigger the compositor to send a new Configure event.
        let version = {
            let s = hud_state.lock().unwrap();
            s.version
        };

        if version != wl.last_render_version {
            let suggestions = {
                let s = hud_state.lock().unwrap();
                s.suggestions.clone()
            };

            if suggestions.is_empty() {
                // Unmap the surface
                if let Some(ref surf) = wl.surface {
                    surf.attach(None as Option<&wl_buffer::WlBuffer>, 0, 0);
                    surf.commit();
                }
            } else {
                render_and_present(&mut wl, &renderer, &shm, &qh, &suggestions);
            }

            wl.last_render_version = version;
        }

        // Auto-fade: clear after TTL (only when surface has active content)
        if wl.last_render_version > 0 {
            let (elapsed, has_suggestions) = {
                let s = hud_state.lock().unwrap();
                (s.last_update.elapsed(), !s.suggestions.is_empty())
            };
            if has_suggestions && elapsed.as_secs() >= config.suggestion_ttl_sec {
                if let Some(ref surf) = wl.surface {
                    surf.attach(None as Option<&wl_buffer::WlBuffer>, 0, 0);
                    surf.commit();
                }
                {
                    let mut s = hud_state.lock().unwrap();
                    s.suggestions.clear();
                    s.version += 1;
                }
                wl.last_render_version = 0;
            }
        }

        // Non-blocking dispatch of already-queued events
        match event_queue.dispatch_pending(&mut wl) {
            Ok(n) if n > 0 => { /* events handled */ }
            Ok(_) => {
                // No pending events — poll for more with timeout
                if let Some(guard) = event_queue.prepare_read() {
                    let fd = guard.connection_fd();
                    let raw_fd = fd.as_raw_fd();
                    let mut pfd = libc::pollfd {
                        fd: raw_fd,
                        events: libc::POLLIN,
                        revents: 0,
                    };
                    unsafe { libc::poll(&mut pfd, 1, 50) };
                    let _ = guard.read();
                }
                let _ = event_queue.dispatch_pending(&mut wl);
            }
            Err(e) => {
                log::error!("Wayland dispatch error: {e}");
                break;
            }
        }
    }

    log::info!("Wayland HUD thread exiting");
    Ok(())
}

// ── SHM buffer helpers ─────────────────────────────────────────────────────

fn ensure_shm_buffer(
    wl: &mut WlState,
    shm: &wl_shm::WlShm,
    qh: &QueueHandle<WlState>,
    w: u32,
    h: u32,
) {
    let stride = (w * 4) as i32;
    let need_size = (stride * h as i32) as usize;
    let current_size = wl.mmap.as_ref().map(|m| m.len()).unwrap_or(0);

    // Only recreate if size changed or no buffer exists
    if current_size == need_size && wl.buffer.is_some() {
        return;
    }

    // Tear down old buffer
    if let Some(buf) = wl.buffer.take() {
        buf.destroy();
    }
    if let Some(pool) = wl.pool.take() {
        pool.destroy();
    }
    wl.mmap.take();

    let file = tempfile().expect("SHM tempfile");
    file.set_len(need_size as u64).expect("SHM set_len");

    let mmap = unsafe { MmapMut::map_mut(&file).expect("SHM mmap") };

    let raw_fd = file.as_fd();
    let pool = shm.create_pool(raw_fd, need_size as i32, qh, ());
    let buffer = pool.create_buffer(0, w as i32, h as i32, stride, wl_shm::Format::Argb8888, qh, ());

    wl.pool = Some(pool);
    wl.buffer = Some(buffer);
    wl.mmap = Some(mmap);
}

fn render_and_present(
    wl: &mut WlState,
    renderer: &Arc<Mutex<Renderer>>,
    shm: &wl_shm::WlShm,
    qh: &QueueHandle<WlState>,
    suggestions: &[(String, String)],
) {
    let w = wl.surface_width.max(1);

    let result = {
        let mut r = renderer.lock().unwrap();
        if r.width != w {
            *r = Renderer::new(w, 120);
        }
        r.render(suggestions)
    };

    let h = result.needed_height;
    ensure_shm_buffer(wl, shm, qh, w, h);

    // Copy pixmap (RGBA) → mmap (BGRA = ARGB8888 on little-endian)
    let src = result.pixmap.data();
    let dst = wl.mmap.as_mut().expect("mmap missing");
    let len = src.len().min(dst.len());

    for i in (0..len).step_by(4) {
        dst[i] = src[i + 2];
        dst[i + 1] = src[i + 1];
        dst[i + 2] = src[i];
        dst[i + 3] = src[i + 3];
    }

    // Resize layer surface if needed
    if h != wl.surface_height {
        if let Some(ref ls) = wl.layer_surface {
            ls.set_size(w, h);
        }
        wl.surface_height = h;
    }

    if let (Some(ref surf), Some(ref buf)) = (wl.surface.as_ref(), wl.buffer.as_ref()) {
        surf.attach(Some(buf), 0, 0);
        surf.damage_buffer(0, 0, w as i32, h as i32);
        surf.commit();
    }
}
