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

### zsh + zinit (recommended)

One-liner — installs the prebuilt binary and wires up the `Ctrl+Y` keybinding:

```zsh
zinit ice wait lucid from'gh-r' as'program' \
  atload'eval "$(ch init zsh)"'
zinit load Amdhj22/clipboard-rs
```

### Plain zsh (no plugin manager)

Install the binary, then add one line to `~/.zshrc`:

```bash
cargo install --git https://github.com/Amdhj22/clipboard-rs
```

```zsh
# ~/.zshrc
eval "$(ch init zsh)"
```

`ch init zsh` prints the ZLE widget and binds it to `Ctrl+Y`. Override the key
with `CH_KEY='^G'` before the eval, or disable binding with `CH_NO_BIND=1`.

### From source

```bash
git clone https://github.com/Amdhj22/clipboard-rs
cd clipboard-rs
cargo install --path .
```

### Requirements

- macOS (Linux untested)
- Rust 1.70+ (only for source builds)
- `fzf` optional — only needed for `ch fzf`

### Customizing the keybinding

By default `ch init zsh` binds the picker to **Ctrl+Y**. The widget is named
`ch-widget`, so any zsh `bindkey` line can map an extra key to it.

**Change the default key** (replace, not add): set `CH_KEY` before the eval.

```zsh
CH_KEY='^G' eval "$(ch init zsh)"          # plain zsh
```

```zsh
# zinit equivalent — feed CH_KEY into the atclone that generates init.zsh
zinit ice wait"0c" lucid from'gh-r' as'program' pick'ch' \
  atclone"ln -sf \$PWD/ch \$ZPFX/bin/ch && CH_KEY='^G' \$ZPFX/bin/ch init zsh > init.zsh" \
  atpull'%atclone' \
  atload'source $ZINIT[PLUGINS_DIR]/Amdhj22---clipboard-rs/init.zsh'
zinit light Amdhj22/clipboard-rs
```

**Add an extra key** (keep Ctrl+Y and add another, e.g. `↓`):

```zsh
# plain zsh — after the eval line
eval "$(ch init zsh)"
bindkey '^[[B' ch-widget                   # ↓ also opens the picker
```

```zsh
# zinit — extend atload with the extra bindkey
zinit ice wait"0c" lucid from'gh-r' as'program' pick'ch' \
  atclone"ln -sf \$PWD/ch \$ZPFX/bin/ch && \$ZPFX/bin/ch init zsh > init.zsh" \
  atpull'%atclone' \
  atload"source \$ZINIT[PLUGINS_DIR]/Amdhj22---clipboard-rs/init.zsh; bindkey '^[[B' ch-widget"
zinit light Amdhj22/clipboard-rs
```

> Heads-up: `↓` (`'^[[B'`) is normally bound to `down-line-or-history`
> (or `history-substring-search-down` if you use that plugin). Rebinding it
> hijacks history navigation; keep this in mind before mapping it.

**Disable the default bind entirely** (register the widget without any key,
useful when you want to bind it yourself elsewhere):

```zsh
CH_NO_BIND=1 eval "$(ch init zsh)"
bindkey '^[c' ch-widget                    # Alt+C
```

**Common zsh key notations**:

| Key | `bindkey` form |
|-----|----------------|
| Ctrl+Y | `'^Y'` |
| Ctrl+G | `'^G'` |
| Alt+Y / Meta+Y | `'^[y'` |
| ↑ | `'^[[A'` |
| ↓ | `'^[[B'` |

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

**3. Set up shell integration** so `Ctrl+Y` opens the picker inline — see the
[Installation](#installation) section above. After `source ~/.zshrc`, press
`Ctrl+Y` at any prompt to open the picker; the selected text is inserted at the
cursor position.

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
ch init zsh                 Print zsh integration script (for eval)
ch --version
```

### Picker keybindings

| Key | Action |
|-----|--------|
| Type | Fuzzy filter |
| `Ctrl+N` / `↓` | Next entry |
| `Ctrl+P` / `↑` | Previous entry |
| `1`–`9`, `0` | Jump to N rows below the cursor (vim-style; when search is empty) |
| `Enter` | Confirm selection |
| `Esc` | Cancel |
| `Backspace` | Delete search character |

Quick-select numbers are **relative to the cursor**, similar to vim's
`relativenumber` mode. The highlighted row carries no digit; the row directly
below it is `1`, the next `2`, and so on down to `0` for the 10th row below.
Combined with `↑`/`↓` (or `Ctrl+P`/`Ctrl+N`) this lets you reach any entry in
the visible window with a single key.

---

## Auto-start Daemon (macOS)

Easiest way — let `ch` generate and load the LaunchAgent for you:

```bash
ch service install
```

This writes `~/Library/LaunchAgents/com.clipboard-rs.daemon.plist` pointing at the
currently installed `ch` binary, then runs `launchctl load`. Logs are written to
`~/.local/state/clipboard-rs/daemon.log`.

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
            ~/.local/share/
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

## File locations

`ch` follows the XDG Base Directory layout on every platform (macOS too, so a
dotfiles workflow stays consistent across machines). `$XDG_*_HOME` env vars are
honored if set.

| Path | Purpose |
|------|---------|
| `~/.config/clipboard-rs/config.toml` | optional user settings |
| `~/.local/share/clipboard-rs/history.json` | clipboard history (auto-migrated from `~/Library/Application Support/` on first run) |
| `~/.local/state/clipboard-rs/daemon.pid` | running daemon's PID |
| `~/.local/state/clipboard-rs/daemon.log` | `launchd`-managed daemon log |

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
