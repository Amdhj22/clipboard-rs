mod clipboard;
mod config;
mod daemon;
mod fzf;
mod models;
mod storage;
mod ui;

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
    let cfg = config::load();

    match cli.command {
        Some(Cmd::Daemon) => {
            daemon::run(&cfg)?;
        }

        Some(Cmd::Fzf) => {
            let history = storage::load();
            if history.entries.is_empty() {
                eprintln!("No clipboard history. Run `ch daemon` first.");
                return Ok(());
            }
            if let Some(text) = fzf::pick(&history.entries)? {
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
                    .take(cfg.ui.preview_width)
                    .collect();
                println!("{:>3}  {preview}", i + 1);
            }
        }

        Some(Cmd::Clear) => {
            let history = models::History::default();
            storage::save(&history)?;
            eprintln!("Clipboard history cleared.");
        }

        None => {
            let history = storage::load();
            if let Some(text) = ui::run(history.recent(cfg.ui.picker_count), &cfg.ui)? {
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
