use serde::{Deserialize, Serialize};

use super::ClipEntry;

const MAX_HISTORY: usize = 500;
const MAX_ENTRY_BYTES: usize = 100_000;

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
