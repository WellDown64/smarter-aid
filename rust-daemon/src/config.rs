use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonConfig {
    #[serde(default = "default_socket_path")]
    pub socket_path: String,

    #[serde(default = "default_hud_position")]
    pub hud_position: String,

    #[serde(default = "default_max_suggestions")]
    pub max_suggestions_visible: usize,

    #[serde(default = "default_suggestion_ttl")]
    pub suggestion_ttl_sec: u64,

    #[serde(default = "default_capture_interval")]
    pub capture_interval_sec: u64,
}

fn default_socket_path() -> String {
    "/tmp/smarteraidd.sock".into()
}

fn default_hud_position() -> String {
    "bottom-right".into()
}

fn default_max_suggestions() -> usize {
    3
}

fn default_suggestion_ttl() -> u64 {
    15
}

fn default_capture_interval() -> u64 {
    3
}

impl Default for DaemonConfig {
    fn default() -> Self {
        DaemonConfig {
            socket_path: default_socket_path(),
            hud_position: default_hud_position(),
            max_suggestions_visible: default_max_suggestions(),
            suggestion_ttl_sec: default_suggestion_ttl(),
            capture_interval_sec: default_capture_interval(),
        }
    }
}

impl DaemonConfig {
    pub fn from_file(path: &str) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: DaemonConfig = toml::from_str(&content)?;
        Ok(config)
    }
}
