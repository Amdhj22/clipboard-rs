use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use serde::Deserialize;

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Config {
    pub history: HistoryConfig,
    pub ui: UiConfig,
    pub daemon: DaemonConfig,
}

#[derive(Deserialize)]
#[serde(default)]
pub struct HistoryConfig {
    pub max_entries: usize,
    pub max_entry_bytes: usize,
}

#[derive(Deserialize)]
#[serde(default)]
pub struct UiConfig {
    pub inline_height: u16,
    pub picker_count: usize,
    pub preview_width: usize,
}

#[derive(Deserialize)]
#[serde(default)]
pub struct DaemonConfig {
    pub poll_interval_ms: u64,
}

impl Default for HistoryConfig {
    fn default() -> Self {
        Self {
            max_entries: 500,
            max_entry_bytes: 100_000,
        }
    }
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            inline_height: 12,
            picker_count: 10,
            preview_width: 120,
        }
    }
}

impl Default for DaemonConfig {
    fn default() -> Self {
        Self {
            poll_interval_ms: 500,
        }
    }
}

impl DaemonConfig {
    pub fn poll_interval(&self) -> Duration {
        Duration::from_millis(self.poll_interval_ms)
    }
}

pub fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("clipboard-rs")
        .join("config.toml")
}

pub fn load() -> Config {
    let path = config_path();
    let Ok(content) = fs::read_to_string(&path) else {
        return Config::default();
    };
    toml::from_str(&content).unwrap_or_else(|e| {
        eprintln!("warning: failed to parse config ({}), using defaults", e);
        Config::default()
    })
}
