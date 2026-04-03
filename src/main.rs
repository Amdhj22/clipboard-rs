mod clipboard;
mod daemon;
mod storage;
mod ui;

use std::{
    io::Write,
    process::{Command, Stdio},
};

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "ch", about = "Clipboard history manager", version)]
struct Cli {
    #[arg(long, hide = true)]
    output_file: Option<std::path::PathBuf>,

    #[command(subcommand)]
    command: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    #[command(about = "Start the background daemon to capture clipboard changes")]
    Daemon,
    #[command(about = "Search clipboard history with fzf")]
    Fzf,
    #[command(about = "List clipboard history")]
    List {
        #[arg(short, long, default_value = "10")]
        count: usize,
    },
    #[command(about = "Clear clipboard history")]
    Clear,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Cmd::Daemon) => {
            daemon::run()?;
        }

        Some(Cmd::Fzf) => {
            let history = storage::load();
            let entries = history.entries.as_slice();
            if entries.is_empty() {
                eprintln!("No clipboard history. Run `ch daemon` first.");
                return Ok(());
            }
            let selected = pick_with_fzf(entries)?;
            if let Some(text) = selected {
                clipboard::write(&text)?;
            }
        }

        Some(Cmd::List { count }) => {
            let history = storage::load();
            for (i, entry) in history.recent(count).iter().enumerate() {
                let preview: String = entry
                    .text
                    .lines()
                    .next()
                    .unwrap_or("")
                    .chars()
                    .take(80)
                    .collect();
                println!("{:>3}  {preview}", i + 1);
            }
        }

        Some(Cmd::Clear) => {
            let history = storage::History::default();
            storage::save(&history)?;
            eprintln!("Clipboard history cleared.");
        }

        None => {
            let history = storage::load();
            let entries = history.recent(10).to_vec();

            if let Some(text) = ui::run(entries)? {
                clipboard::write(&text)?;
                if let Some(path) = cli.output_file {
                    std::fs::write(path, &text)?;
                } else {
                    eprint!("{text}");
                }
            }
        }
    }

    Ok(())
}

fn pick_with_fzf(entries: &[storage::ClipEntry]) -> anyhow::Result<Option<String>> {
    let display: Vec<String> = entries
        .iter()
        .map(|e| e.text.lines().collect::<Vec<_>>().join(" ↵ "))
        .collect();

    let mut child = Command::new("fzf")
        .args(["--read0", "--ansi"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| anyhow::anyhow!("fzf not found. Install with: brew install fzf"))?;

    {
        let stdin = child
            .stdin
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("failed to open fzf stdin"))?;
        for line in &display {
            write!(stdin, "{line}\0")?;
        }
    }

    let output = child.wait_with_output()?;

    match output.status.code() {
        Some(0) => {
            let selected_display = String::from_utf8_lossy(&output.stdout).trim().to_string();
            let original = display
                .iter()
                .zip(entries.iter())
                .find(|(d, _)| d.as_str() == selected_display)
                .map(|(_, e)| e.text.clone());
            Ok(original)
        }
        Some(1) | Some(130) => Ok(None),
        _ => anyhow::bail!("fzf exited with {:?}", output.status),
    }
}
