use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};

use crate::{clipboard, config::Config, storage};

const SAVE_INTERVAL: Duration = Duration::from_secs(5);

pub fn pid_path() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("clipboard-rs")
        .join("daemon.pid")
}

/// Run the daemon in the foreground. Writes a PID file so that
/// `ch daemon stop`/`status` can find this process.
pub fn run(cfg: &Config) -> Result<()> {
    if let Some(existing) = read_pid()? {
        if is_alive(existing) {
            // Exit code 0 so launchd's KeepAlive (with SuccessfulExit=false)
            // does not loop us forever when a stray daemon is already running.
            eprintln!("daemon already running (pid {existing}), exiting");
            return Ok(());
        }
        // Stale pid file from a previous crash — clean up before claiming it.
        let _ = fs::remove_file(pid_path());
    }

    write_pid(std::process::id())?;
    let _guard = PidFileGuard;

    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })?;

    let poll_interval = cfg.daemon.poll_interval();
    let max_entries = cfg.history.max_entries;
    let max_entry_bytes = cfg.history.max_entry_bytes;

    let mut history = storage::load();
    let mut last = clipboard::read().unwrap_or_default();
    let mut dirty = false;
    let mut last_save = Instant::now();

    eprintln!(
        "clipboard-rs daemon running (pid {}, Ctrl+C or SIGTERM to stop)",
        std::process::id()
    );

    while running.load(Ordering::SeqCst) {
        if let Some(current) = clipboard::read() {
            if current != last {
                last = current.clone();
                history.push(current, max_entries, max_entry_bytes);
                dirty = true;
            }
        }

        if dirty && last_save.elapsed() >= SAVE_INTERVAL {
            if let Err(e) = storage::save(&history) {
                eprintln!("failed to save history: {e}");
            } else {
                dirty = false;
                last_save = Instant::now();
            }
        }

        std::thread::sleep(poll_interval);
    }

    if dirty {
        if let Err(e) = storage::save(&history) {
            eprintln!("failed to save history on exit: {e}");
        }
    }

    eprintln!("daemon stopped");
    Ok(())
}

/// Spawn the daemon detached from the current terminal and return.
///
/// On Unix we re-exec the current binary as `ch daemon`, redirect stdio to
/// /dev/null and call `setsid` in the child so the daemon survives the
/// terminal being closed.
#[cfg(unix)]
pub fn spawn_background() -> Result<()> {
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};

    if let Some(pid) = read_pid()? {
        if is_alive(pid) {
            eprintln!("daemon already running (pid {pid})");
            return Ok(());
        }
        let _ = fs::remove_file(pid_path());
    }

    let exe = std::env::current_exe().context("failed to locate own executable")?;
    let mut cmd = Command::new(&exe);
    cmd.arg("daemon")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    // SAFETY: setsid is async-signal-safe, so it is valid to call between
    // fork() and exec(). It detaches the child from the parent's session
    // and controlling terminal.
    unsafe {
        cmd.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }

    let child = cmd.spawn().context("failed to spawn background daemon")?;
    println!("daemon started in background (pid {})", child.id());
    Ok(())
}

#[cfg(not(unix))]
pub fn spawn_background() -> Result<()> {
    bail!("--background is only supported on Unix platforms")
}

/// Send SIGTERM to the daemon recorded in the PID file.
#[cfg(unix)]
pub fn stop() -> Result<()> {
    let Some(pid) = read_pid()? else {
        bail!("no daemon running (no pid file at {})", pid_path().display());
    };
    if !is_alive(pid) {
        let _ = fs::remove_file(pid_path());
        bail!("no daemon running (stale pid file removed)");
    }

    let rc = unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
    if rc != 0 {
        return Err(std::io::Error::last_os_error()).context("failed to send SIGTERM");
    }
    println!("sent SIGTERM to pid {pid}");
    Ok(())
}

#[cfg(not(unix))]
pub fn stop() -> Result<()> {
    bail!("`ch daemon stop` is only supported on Unix platforms")
}

/// Send SIGTERM to a running daemon and block until it exits or `timeout`
/// elapses. Used by `ch service install` to absorb stray daemons (e.g. one
/// previously started with `ch daemon -d` outside of launchd) before
/// registering the LaunchAgent. Returns true if a live daemon was stopped.
#[cfg(unix)]
pub fn ensure_stopped(timeout: Duration) -> Result<bool> {
    let Some(pid) = read_pid()? else {
        return Ok(false);
    };
    if !is_alive(pid) {
        let _ = fs::remove_file(pid_path());
        return Ok(false);
    }

    let rc = unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
    if rc != 0 {
        return Err(std::io::Error::last_os_error())
            .context(format!("failed to send SIGTERM to pid {pid}"));
    }

    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if !is_alive(pid) {
            // PidFileGuard::drop normally removes the pid file, but clean up
            // defensively in case the daemon was killed before reaching it.
            let _ = fs::remove_file(pid_path());
            return Ok(true);
        }
        std::thread::sleep(Duration::from_millis(100));
    }

    bail!("daemon (pid {pid}) did not exit within {timeout:?}")
}

#[cfg(not(unix))]
pub fn ensure_stopped(_timeout: Duration) -> Result<bool> {
    Ok(false)
}

/// Print a short status line for the daemon.
pub fn status() -> Result<()> {
    let path = pid_path();
    match read_pid()? {
        Some(pid) if is_alive(pid) => {
            println!("running  (pid {pid})");
            println!("pid file: {}", path.display());
        }
        Some(pid) => {
            println!("not running  (stale pid file lists {pid})");
            println!("pid file: {}", path.display());
        }
        None => {
            println!("not running");
        }
    }
    Ok(())
}

fn read_pid() -> Result<Option<u32>> {
    match fs::read_to_string(pid_path()) {
        Ok(s) => Ok(s.trim().parse().ok()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).context("failed to read pid file"),
    }
}

fn write_pid(pid: u32) -> Result<()> {
    let path = pid_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, pid.to_string()).context("failed to write pid file")
}

#[cfg(unix)]
fn is_alive(pid: u32) -> bool {
    // kill(pid, 0) only checks that the process exists and we have permission
    // to signal it — it does not actually deliver a signal.
    unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
}

#[cfg(not(unix))]
fn is_alive(_pid: u32) -> bool {
    // On non-Unix platforms we can't probe cheaply; assume any pid file means
    // the daemon is running.
    true
}

/// Removes the PID file on graceful shutdown. SIGKILL or a crash will leave
/// a stale file behind — `is_alive` detects that on the next start.
struct PidFileGuard;

impl Drop for PidFileGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(pid_path());
    }
}
