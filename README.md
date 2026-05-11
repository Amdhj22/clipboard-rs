# ch — Clipboard History Manager

A fast, terminal-native clipboard history manager. Captures everything you copy, lets you search and paste from your history without leaving the keyboard.

Inspired by [atuin](https://github.com/atuinsh/atuin) — appears inline below your prompt, not in a separate window.

```
❯ git clone _
> _
 clipboard history  10/14
>  1 git clone https://github.com/atuinsh/atuin
   2 cargo build --release
   3 cd ~/workspace
   4 brew install fzf
   5 echo "hello world"
```

---

## Features

- **Inline TUI** — appears below your prompt, just like atuin
- **Fuzzy search** — type to filter in real-time
- **Persistent history** — up to 500 entries saved to disk
- **Shell integration** — paste selected text directly into your prompt
- **fzf support** — optional full-history search via `ch fzf`
- **Auto-dedup** — duplicate entries bubble to the top instead of stacking

---

## Installation

### From source

```bash
git clone https://github.com/Amdhj22/clipboard-rs
cd clipboard-rs
cargo install --path .
```

### Requirements

- macOS (Linux untested)
- Rust 1.70+
- `fzf` optional — only needed for `ch fzf`

---

## Quick Start

**1. Start the daemon** (captures clipboard changes in the background):

```bash
ch daemon            # foreground (Ctrl+C to stop)
ch daemon -d         # detach and run in the background
ch daemon status     # is it running?
ch daemon stop       # send SIGTERM via the pid file
```

Or, register it as a launchd service so it starts at login and is auto-restarted:

```bash
ch service install   # writes the LaunchAgent plist and loads it
ch service status
ch service uninstall
```

**2. Open the picker:**

```bash
ch
```

**3. Set up shell integration** so `Ctrl+Y` opens the picker inline:

```zsh
# ~/.zshrc
_ch_widget() {
  emulate -L zsh
  zle -I
  local output
  output=$(ch 3>&1 1>&2 2>&3)
  if [[ -n $output ]]; then
    LBUFFER+=$output
    RBUFFER=""
  fi
  zle reset-prompt
}
zle -N ch-widget _ch_widget
bindkey '^Y' ch-widget
```

After `source ~/.zshrc`, press `Ctrl+Y` at any prompt to open the picker. The selected text is inserted at the cursor position.

---

## Usage

```
ch                          Open the interactive picker (last 10 entries)
ch daemon                   Run the clipboard watcher in the foreground
ch daemon -d                Run the clipboard watcher detached in the background
ch daemon status            Show daemon status (running PID or stale pid file)
ch daemon stop              Stop the running daemon (SIGTERM via pid file)
ch service install          Register as a launchd LaunchAgent (macOS)
ch service uninstall        Unload and remove the LaunchAgent
ch service status           Show launchd registration status
ch list                     Print last 10 entries
ch list --count 25          Print last 25 entries
ch fzf                      Search full history with fzf
ch clear                    Clear all history
ch --version
```

### Picker keybindings

| Key | Action |
|-----|--------|
| Type | Fuzzy filter |
| `Ctrl+N` / `↓` | Next entry |
| `Ctrl+P` / `↑` | Previous entry |
| `1`–`9`, `0` | Select by number (when search is empty) |
| `Enter` | Confirm selection |
| `Esc` | Cancel |
| `Backspace` | Delete search character |

---

## Auto-start Daemon (macOS)

Easiest way — let `ch` generate and load the LaunchAgent for you:

```bash
ch service install
```

This writes `~/Library/LaunchAgents/com.clipboard-rs.daemon.plist` pointing at the
currently installed `ch` binary, then runs `launchctl load`. Logs are written to
`~/Library/Caches/clipboard-rs/daemon.log`.

`ch service uninstall` reverses both steps. `ch service status` reports whether
launchd has it loaded and the current PID.

---

## How It Works

```
┌─────────────────────────────────────────────┐
│  ch daemon                                  │
│  polls clipboard every 500ms               │
│  deduplicates + saves to history.json      │
└───────────────────┬─────────────────────────┘
                    │
                    ▼
         ~/Library/Application Support/
              clipboard-rs/history.json
                    │
                    ▼
┌─────────────────────────────────────────────┐
│  ch (TUI)                                   │
│  reads history → ratatui inline picker     │
│  selected text → written to stderr         │
│  zsh widget captures → inserts at cursor   │
└─────────────────────────────────────────────┘
```

History is stored at:
- **macOS**: `~/Library/Application Support/clipboard-rs/history.json`
- **Linux**: `~/.local/share/clipboard-rs/history.json`

---

## Tech Stack

| Crate | Purpose |
|-------|---------|
| [ratatui](https://github.com/ratatui-org/ratatui) | TUI rendering |
| [crossterm](https://github.com/crossterm-rs/crossterm) | Terminal I/O |
| [arboard](https://github.com/1Password/arboard) | Clipboard access |
| [clap](https://github.com/clap-rs/clap) | CLI argument parsing |
| [fuzzy-matcher](https://github.com/lotabout/fuzzy-matcher) | Inline fuzzy search |
| [serde_json](https://github.com/serde-rs/json) | History persistence |
| [ctrlc](https://github.com/Detegr/rust-ctrlc) | Signal handling |

---

## License

MIT
