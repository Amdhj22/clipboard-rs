mod clipboard;
mod daemon;
mod storage;
mod ui;

use std::{io::Write, process::{Command, Stdio}};

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "ch", about = "Clipboard history manager")]
struct Cli {
    #[arg(long)]
    output_file: Option<std::path::PathBuf>,

    #[command(subcommand)]
    command: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    Daemon,
    Fzf,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Some(Cmd::Daemon) => {
            daemon::run().await?;
        }

        Some(Cmd::Fzf) => {
            let history = storage::load();
            let entries = history.recent(500);
            if entries.is_empty() {
                eprintln!("No clipboard history. Run `ch daemon` first.");
                return Ok(());
            }
            let selected = pick_with_fzf(entries.iter().map(|e| e.text.as_str()))?;
            if let Some(text) = selected {
                clipboard::write(&text)?;
            }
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

fn pick_with_fzf<'a>(items: impl Iterator<Item = &'a str>) -> anyhow::Result<Option<String>> {
    let mut child = Command::new("fzf")
        .args(["--read0", "--ansi"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| anyhow::anyhow!("fzf not found. Install with: brew install fzf"))?;

    {
        let stdin = child.stdin.as_mut().unwrap();
        for item in items {
            let single_line: String = item.lines().collect::<Vec<_>>().join(" ↵ ");
            write!(stdin, "{single_line}\0")?;
        }
    }

    let output = child.wait_with_output()?;

    match output.status.code() {
        Some(0) => {
            let selected = String::from_utf8_lossy(&output.stdout)
                .trim()
                .to_string();
            Ok(Some(selected))
        }
        Some(1) | Some(130) => Ok(None),
        _ => anyhow::bail!("fzf exited with {:?}", output.status),
    }
}
