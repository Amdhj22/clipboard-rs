use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::{clipboard, storage};

const POLL_INTERVAL: Duration = Duration::from_millis(500);
const SAVE_INTERVAL: Duration = Duration::from_secs(5);

pub fn run() -> anyhow::Result<()> {
    let running = Arc::new(AtomicBool::new(true));
    let r = Arc::clone(&running);

    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })?;

    let mut history = storage::load();
    let mut last = clipboard::read().unwrap_or_default();
    let mut dirty = false;
    let mut last_save = Instant::now();

    eprintln!("clipboard-rs daemon running (Ctrl+C to stop)");

    while running.load(Ordering::SeqCst) {
        if let Some(current) = clipboard::read() {
            if current != last {
                last = current.clone();
                history.push(current);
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

        std::thread::sleep(POLL_INTERVAL);
    }

    if dirty {
        if let Err(e) = storage::save(&history) {
            eprintln!("failed to save history on exit: {e}");
        }
    }

    eprintln!("\ndaemon stopped");
    Ok(())
}
