//! XDG-style application paths.
//!
//! On Linux these match the spec directly. On macOS we deliberately *do not*
//! use `~/Library/Application Support` / `~/Library/Caches` — keeping the
//! same layout on both platforms makes a dotfiles workflow consistent and
//! gives a single mental model for where things live:
//!
//! - `config_dir()` — user-edited settings (`~/.config/clipboard-rs/`)
//! - `data_dir()` — long-lived data the user would miss if it disappeared
//!   (history) — `~/.local/share/clipboard-rs/`
//! - `state_dir()` — runtime state that survives reboots but isn't curated
//!   (pid file, daemon log) — `~/.local/state/clipboard-rs/`
//!
//! Each function respects the corresponding `XDG_*_HOME` environment variable
//! if set.

use std::path::PathBuf;

const APP_NAME: &str = "clipboard-rs";

pub fn config_dir() -> PathBuf {
    xdg_dir("XDG_CONFIG_HOME", ".config")
}

pub fn data_dir() -> PathBuf {
    xdg_dir("XDG_DATA_HOME", ".local/share")
}

pub fn state_dir() -> PathBuf {
    xdg_dir("XDG_STATE_HOME", ".local/state")
}

fn xdg_dir(env_var: &str, fallback: &str) -> PathBuf {
    std::env::var_os(env_var)
        .map(PathBuf::from)
        .or_else(|| dirs::home_dir().map(|h| h.join(fallback)))
        .unwrap_or_else(|| PathBuf::from("."))
        .join(APP_NAME)
}
