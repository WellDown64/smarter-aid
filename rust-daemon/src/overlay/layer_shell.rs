// NOTE: The HUD currently stores suggestion state in-memory but does NOT yet
// render to a visible Wayland surface. To complete the HUD display pipeline:
//
// 1. Connect to the Wayland display via wayland-client
// 2. Bind wl_compositor, wl_shm, and zwlr_layer_shell_v1
// 3. Create a wl_surface and zwlr_layer_surface_v1 (overlay layer, anchor bottom-right)
// 4. In a frame-callback render loop, call Renderer::render_suggestions() to produce
//    a PNG frame, copy it to a wl_shm_pool buffer, and attach+commit to the surface
// 5. Handle surface configure events for size negotiation
// 6. Auto-fade timers: spawn a task that clears suggestions after suggestion_ttl_sec
// 7. Escape key dismiss: watch input events for ESC and clear the HUD
//
// Until this is implemented, suggestions are stored in memory and accessible
// via state_handle() for testing, but nothing appears on the user's screen.

use std::sync::{Arc, Mutex};

pub struct HudState {
    pub suggestions: Vec<(String, String)>, // (id, text)
    pub running: bool,
}

impl HudState {
    pub fn new() -> Self {
        HudState {
            suggestions: Vec::new(),
            running: true,
        }
    }
}

pub struct Hud {
    state: Arc<Mutex<HudState>>,
}

impl Hud {
    pub fn new() -> Self {
        Hud {
            state: Arc::new(Mutex::new(HudState::new())),
        }
    }

    pub fn state_handle(&self) -> Arc<Mutex<HudState>> {
        self.state.clone()
    }

    pub fn update_suggestions(&self, texts: Vec<(String, String)>) {
        let mut state = self.state.lock().unwrap();
        state.suggestions = texts;
    }

    pub fn show_pause_indicator(&self) {
        let mut state = self.state.lock().unwrap();
        state.suggestions = vec![("pause".into(), "Paused".into())];
    }

    pub fn clear(&self) {
        let mut state = self.state.lock().unwrap();
        state.suggestions.clear();
    }
}
