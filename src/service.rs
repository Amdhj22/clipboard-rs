//! launchd integration for macOS. Generates a per-user LaunchAgent so the
//! daemon starts at login and is restarted by launchd if it crashes.
//!
//! Linux/systemd support is intentionally omitted for now — `ch daemon
//! --background` covers the ad-hoc case, and adding systemd correctly means
//! deciding between user vs. system units, which is out of scope.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use anyhow::{bail, Context, Result};

use crate::daemon;

const LABEL: &str = "com.clipboard-rs.daemon";

/// Time to wait for a stray daemon to exit after SIGTERM before giving up.
const STOP_TIMEOUT: Duration = Duration::from_secs(3);

pub fn install() -> Result<()> {
    ensure_macos()?;

    let exe = std::env::current_exe().context("failed to locate own executable")?;
    let plist = plist_path()?;
    let log = log_path()?;

    if let Some(parent) = plist.parent() {
        fs::create_dir_all(parent).context("failed to create LaunchAgents directory")?;
    }
    if let Some(parent) = log.parent() {
        fs::create_dir_all(parent).context("failed to create log directory")?;
    }

    // Unload any prior copy first so launchctl stops keeping the daemon alive,
    // then absorb any stray instance launchd doesn't know about (e.g. one that
    // was started earlier with `ch daemon -d`). Without this, the new
    // LaunchAgent would inherit a live pid file and exit immediately on every
    // launchd restart attempt.
    if plist.exists() {
        let _ = Command::new("launchctl").arg("unload").arg(&plist).status();
    }
    if daemon::ensure_stopped(STOP_TIMEOUT)? {
        println!("stopped existing daemon");
    }

    let content = render_plist(&exe.display().to_string(), &log.display().to_string());
    fs::write(&plist, content).context("failed to write launchd plist")?;
    println!("wrote {}", plist.display());

    let status = Command::new("launchctl")
        .arg("load")
        .arg(&plist)
        .status()
        .context("failed to invoke launchctl")?;
    if !status.success() {
        bail!("launchctl load exited with {status}");
    }
    println!("loaded {LABEL}");
    println!("logs: {}", log.display());
    Ok(())
}

pub fn uninstall() -> Result<()> {
    ensure_macos()?;

    let plist = plist_path()?;
    if !plist.exists() {
        bail!("service not installed ({} not found)", plist.display());
    }

    let status = Command::new("launchctl")
        .arg("unload")
        .arg(&plist)
        .status()
        .context("failed to invoke launchctl")?;
    if !status.success() {
        eprintln!("warning: launchctl unload exited with {status}");
    }

    fs::remove_file(&plist).context("failed to remove plist")?;
    println!("removed {}", plist.display());
    Ok(())
}

pub fn status() -> Result<()> {
    ensure_macos()?;

    let plist = plist_path()?;
    if !plist.exists() {
        println!("service: not installed");
        return Ok(());
    }
    println!("plist:  {}", plist.display());

    let output = Command::new("launchctl")
        .arg("list")
        .arg(LABEL)
        .output()
        .context("failed to invoke launchctl")?;

    if output.status.success() {
        println!("status: loaded");
        // launchctl list <label> returns a plist-ish blob; surface only the
        // fields that are useful for a quick "is it healthy?" check.
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            let t = line.trim();
            if t.starts_with("\"PID\"") || t.starts_with("\"LastExitStatus\"") {
                println!("  {t}");
            }
        }
    } else {
        println!("status: not loaded");
    }
    Ok(())
}

fn ensure_macos() -> Result<()> {
    if !cfg!(target_os = "macos") {
        bail!("`ch service` currently supports macOS only");
    }
    Ok(())
}

fn plist_path() -> Result<PathBuf> {
    let home = dirs::home_dir().context("home directory not found")?;
    Ok(home
        .join("Library")
        .join("LaunchAgents")
        .join(format!("{LABEL}.plist")))
}

fn log_path() -> Result<PathBuf> {
    let dir = dirs::cache_dir()
        .or_else(dirs::home_dir)
        .context("no cache or home directory available")?;
    Ok(dir.join("clipboard-rs").join("daemon.log"))
}

fn render_plist(exe: &str, log: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{LABEL}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{exe}</string>
        <string>daemon</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <dict>
        <key>SuccessfulExit</key>
        <false/>
    </dict>
    <key>ThrottleInterval</key>
    <integer>10</integer>
    <key>StandardOutPath</key>
    <string>{log}</string>
    <key>StandardErrorPath</key>
    <string>{log}</string>
</dict>
</plist>
"#
    )
}
