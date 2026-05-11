use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

use crate::models::History;
use crate::paths;

pub fn data_path() -> &'static PathBuf {
    static PATH: OnceLock<PathBuf> = OnceLock::new();
    PATH.get_or_init(|| paths::data_dir().join("history.json"))
}

pub fn load() -> History {
    migrate_legacy_history();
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

/// One-time move of history.json from the pre-XDG location (macOS:
/// ~/Library/Application Support/clipboard-rs/, Linux: same as new) to the
/// XDG data dir. No-op once history exists at the new path.
fn migrate_legacy_history() {
    let new = data_path();
    if new.exists() {
        return;
    }
    let Some(legacy_base) = dirs::data_local_dir() else {
        return;
    };
    let legacy = legacy_base.join("clipboard-rs").join("history.json");
    if !legacy.exists() || legacy == *new {
        return;
    }
    if let Some(parent) = new.parent() {
        if let Err(e) = fs::create_dir_all(parent) {
            eprintln!("warning: failed to create {}: {e}", parent.display());
            return;
        }
    }
    if let Err(e) = fs::rename(&legacy, new) {
        eprintln!(
            "warning: failed to migrate history from {} to {}: {e}",
            legacy.display(),
            new.display()
        );
    } else {
        eprintln!("migrated history: {} → {}", legacy.display(), new.display());
    }
}
