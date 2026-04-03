use std::time::Duration;

use tokio::signal;
use tokio::time::interval;

use crate::{clipboard, storage};

pub async fn run() -> anyhow::Result<()> {
    let mut history = storage::load();
    let mut last = clipboard::read().unwrap_or_default();

    let mut tick = interval(Duration::from_millis(500));

    println!("clipboard-rs daemon running (Ctrl+C to stop)");

    loop {
        tokio::select! {
            _ = tick.tick() => {
                if let Some(current) = clipboard::read() {
                    if current != last {
                        last = current.clone();
                        history.push(current);
                        if let Err(e) = storage::save(&history) {
                            eprintln!("failed to save history: {e}");
                        }
                    }
                }
            }
            _ = signal::ctrl_c() => {
                println!("\ndaemon stopped");
                break;
            }
        }
    }

    Ok(())
}
