use serde::{Deserialize, Serialize};

use super::ClipEntry;

#[derive(Serialize, Deserialize, Default)]
pub struct History {
    pub entries: Vec<ClipEntry>,
}

impl History {
    pub fn push(&mut self, text: String, max_entries: usize, max_entry_bytes: usize) {
        if text.len() > max_entry_bytes {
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

        if self.entries.len() > max_entries {
            self.entries.truncate(max_entries);
        }
    }

    pub fn recent(&self, n: usize) -> &[ClipEntry] {
        &self.entries[..n.min(self.entries.len())]
    }
}
