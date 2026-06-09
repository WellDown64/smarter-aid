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
