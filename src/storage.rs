use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

const MAX_HISTORY: usize = 500;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ClipEntry {
    pub text: String,
    pub timestamp: u64,
}

#[derive(Serialize, Deserialize, Default)]
pub struct History {
    pub entries: Vec<ClipEntry>,
}

impl History {
    pub fn push(&mut self, text: String) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        self.entries.retain(|e| e.text != text);

        self.entries.insert(
            0,
            ClipEntry {
                text,
                timestamp: now,
            },
        );

        if self.entries.len() > MAX_HISTORY {
            self.entries.truncate(MAX_HISTORY);
        }
    }

    pub fn recent(&self, n: usize) -> &[ClipEntry] {
        let end = n.min(self.entries.len());
        &self.entries[..end]
    }
}

pub fn data_path() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("clipboard-rs").join("history.json")
}

pub fn load() -> History {
    let path = data_path();
    let Ok(content) = fs::read_to_string(&path) else {
        return History::default();
    };
    serde_json::from_str(&content).unwrap_or_default()
}

pub fn save(history: &History) -> anyhow::Result<()> {
    let path = data_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(history)?;
    fs::write(&path, json)?;
    Ok(())
}
