use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use evdev_rs::enums::{EventCode, EventType, EV_REL};
use evdev_rs::{Device, DeviceWrapper, ReadFlag, ReadStatus};

use crate::ipc::protocol::InputEvent;

pub struct InputCollector {
    events: Arc<Mutex<Vec<InputEvent>>>,
    devices: Vec<Device>,
    key_map: HashMap<u16, String>,
}

impl InputCollector {
    pub fn new() -> anyhow::Result<Self> {
        let mut devices = Vec::new();
        let input_dir = Path::new("/dev/input");

        if input_dir.exists() {
            for entry in std::fs::read_dir(input_dir)? {
                let entry = entry?;
                let path = entry.path();
                let name = path.to_string_lossy();
                if name.contains("event") {
                    if let Ok(device) = Device::new_from_path(&path) {
                        if device.has_event_type(&EventType::EV_KEY)
                            || device.has_event_type(&EventType::EV_REL)
                        {
                            devices.push(device);
                        }
                    }
                }
            }
        }

        Ok(InputCollector {
            events: Arc::new(Mutex::new(Vec::new())),
            devices,
            key_map: build_key_map(),
        })
    }

    pub fn events_handle(&self) -> Arc<Mutex<Vec<InputEvent>>> {
        self.events.clone()
    }

    pub fn drain_events(&self) -> Vec<InputEvent> {
        let mut events = self.events.lock().unwrap();
        std::mem::take(&mut *events)
    }

    pub fn poll(&self) -> anyhow::Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();

        for device in &self.devices {
            while let Ok((status, event)) = device.next_event(ReadFlag::NORMAL) {
                if status != ReadStatus::Success {
                    break;
                }
                let ie = match event.event_code {
                    EventCode::EV_KEY(key) => {
                        let code = key as u16;
                        let key_name = self
                            .key_map
                            .get(&code)
                            .cloned()
                            .unwrap_or_else(|| format!("KEY_{}", code));
                        Some(InputEvent {
                            event_type: "key".into(),
                            key: Some(key_name),
                            modifiers: vec![],
                            x: None,
                            y: None,
                            button: None,
                            dx: None,
                            dy: None,
                            timestamp: now,
                        })
                    }
                    EventCode::EV_REL(rel) => match rel {
                        EV_REL::REL_X => Some(InputEvent {
                            event_type: "mouse_move".into(),
                            key: None,
                            modifiers: vec![],
                            x: None,
                            y: None,
                            button: None,
                            dx: Some(event.value),
                            dy: None,
                            timestamp: now,
                        }),
                        EV_REL::REL_Y => Some(InputEvent {
                            event_type: "mouse_move".into(),
                            key: None,
                            modifiers: vec![],
                            x: None,
                            y: None,
                            button: None,
                            dx: None,
                            dy: Some(event.value),
                            timestamp: now,
                        }),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(ie) = ie {
                    self.events.lock().unwrap().push(ie);
                }
            }
        }
        Ok(())
    }
}

fn build_key_map() -> HashMap<u16, String> {
    let mut map = HashMap::new();

    let common: &[(u16, &str)] = &[
        (1, "ESC"),
        (2, "1"),
        (3, "2"),
        (4, "3"),
        (5, "4"),
        (6, "5"),
        (7, "6"),
        (8, "7"),
        (9, "8"),
        (10, "9"),
        (11, "0"),
        (12, "-"),
        (13, "="),
        (14, "BACKSPACE"),
        (15, "TAB"),
        (16, "Q"),
        (17, "W"),
        (18, "E"),
        (19, "R"),
        (20, "T"),
        (21, "Y"),
        (22, "U"),
        (23, "I"),
        (24, "O"),
        (25, "P"),
        (26, "["),
        (27, "]"),
        (28, "ENTER"),
        (29, "CTRL_LEFT"),
        (30, "A"),
        (31, "S"),
        (32, "D"),
        (33, "F"),
        (34, "G"),
        (35, "H"),
        (36, "J"),
        (37, "K"),
        (38, "L"),
        (39, ";"),
        (40, "'"),
        (41, "`"),
        (42, "SHIFT_LEFT"),
        (43, "\\"),
        (44, "Z"),
        (45, "X"),
        (46, "C"),
        (47, "V"),
        (48, "B"),
        (49, "N"),
        (50, "M"),
        (51, ","),
        (52, "."),
        (53, "/"),
        (54, "SHIFT_RIGHT"),
        (55, "*"),
        (56, "ALT_LEFT"),
        (57, "SPACE"),
        (58, "CAPS_LOCK"),
        (59, "F1"),
        (60, "F2"),
        (61, "F3"),
        (62, "F4"),
        (63, "F5"),
        (64, "F6"),
        (65, "F7"),
        (66, "F8"),
        (67, "F9"),
        (68, "F10"),
        (87, "F11"),
        (88, "F12"),
        (97, "CTRL_RIGHT"),
        (100, "ALT_RIGHT"),
        (102, "HOME"),
        (103, "UP"),
        (104, "PAGEUP"),
        (105, "LEFT"),
        (106, "RIGHT"),
        (107, "END"),
        (108, "DOWN"),
        (109, "PAGEDOWN"),
        (110, "INSERT"),
        (111, "DELETE"),
        (125, "SUPER_LEFT"),
        (126, "SUPER_RIGHT"),
    ];

    for (code, name) in common {
        map.insert(*code, name.to_string());
    }
    map
}
