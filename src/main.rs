mod clipboard;
mod config;
mod daemon;
mod fzf;
mod models;
mod paths;
mod service;
mod shell;
mod storage;
mod ui;

use clap::{Args, Parser, Subcommand};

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
    /// Manage the background clipboard watcher
    Daemon(DaemonArgs),
    /// Register the daemon as a launchd service (macOS)
    Service {
        #[command(subcommand)]
        action: ServiceAction,
    },
    /// Search clipboard history with fzf
    Fzf,
    /// List clipboard history
    List {
        #[arg(short, long, default_value = "10")]
        count: usize,
    },
    /// Clear clipboard history
    Clear,
    /// Print shell integration script (use `eval "$(ch init zsh)"`)
    Init {
        #[arg(value_enum)]
        shell: shell::Shell,
    },
}

/// `ch daemon` accepts either a subcommand (start/stop/status) or a bare
/// invocation that starts the daemon. `--background` is a shortcut for
/// `ch daemon start --background`.
#[derive(Args)]
#[command(args_conflicts_with_subcommands = true)]
struct DaemonArgs {
    #[command(subcommand)]
    action: Option<DaemonAction>,

    /// Detach from the terminal and run in the background
    #[arg(short = 'd', long)]
    background: bool,
}

#[derive(Subcommand)]
enum DaemonAction {
    /// Start the daemon (foreground unless --background)
    Start {
        #[arg(short = 'd', long)]
        background: bool,
    },
    /// Stop a running daemon (sends SIGTERM via the pid file)
    Stop,
    /// Show whether the daemon is running
    Status,
}

#[derive(Subcommand)]
enum ServiceAction {
    /// Write the LaunchAgent plist and load it
    Install,
    /// Unload and remove the LaunchAgent plist
    Uninstall,
    /// Show launchd registration and status
    Status,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let cfg = config::load();

    match cli.command {
        Some(Cmd::Daemon(args)) => {
            let action = args.action.unwrap_or(DaemonAction::Start {
                background: args.background,
            });
            match action {
                DaemonAction::Start { background } => {
                    if background {
                        daemon::spawn_background()?;
                    } else {
                        daemon::run(&cfg)?;
                    }
                }
                DaemonAction::Stop => daemon::stop()?,
                DaemonAction::Status => daemon::status()?,
            }
        }

        Some(Cmd::Service { action }) => match action {
            ServiceAction::Install => service::install()?,
            ServiceAction::Uninstall => service::uninstall()?,
            ServiceAction::Status => service::status()?,
        },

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

        Some(Cmd::Init { shell }) => {
            print!("{}", shell::script(shell));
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
