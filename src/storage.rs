use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

const MAX_HISTORY: usize = 500;
const MAX_ENTRY_BYTES: usize = 100_000;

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
        if text.len() > MAX_ENTRY_BYTES {
            return;
        }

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
        &self.entries[..n.min(self.entries.len())]
    }
}

pub fn data_path() -> &'static PathBuf {
    static PATH: OnceLock<PathBuf> = OnceLock::new();
    PATH.get_or_init(|| {
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("clipboard-rs")
            .join("history.json")
    })
}

pub fn load() -> History {
    let Ok(content) = fs::read_to_string(data_path()) else {
        return History::default();
    };
    serde_json::from_str(&content).unwrap_or_default()
}

pub fn save(history: &History) -> anyhow::Result<()> {
    let path = data_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_string(history)?)?;
    fs::rename(&tmp, path)?;
    Ok(())
}
