use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

use crate::models::History;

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
