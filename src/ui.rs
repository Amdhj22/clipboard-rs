use std::fs::File;
use std::io::{self, IsTerminal, Write};

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    terminal::{disable_raw_mode, enable_raw_mode},
};
use fuzzy_matcher::{skim::SkimMatcherV2, FuzzyMatcher};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, List, ListItem, ListState, Paragraph},
    Terminal, TerminalOptions, Viewport,
};

use crate::storage::ClipEntry;

enum TerminalWriter {
    Stdout(io::Stdout),
    #[cfg(unix)]
    Tty(File),
}

impl TerminalWriter {
    fn new() -> io::Result<Self> {
        let stdout = io::stdout();
        if stdout.is_terminal() {
            return Ok(TerminalWriter::Stdout(stdout));
        }
        #[cfg(unix)]
        {
            Ok(TerminalWriter::Tty(
                File::options().read(true).write(true).open("/dev/tty")?,
            ))
        }
        #[cfg(not(unix))]
        Ok(TerminalWriter::Stdout(stdout))
    }

    fn is_stdout(&self) -> bool {
        matches!(self, TerminalWriter::Stdout(_))
    }
}

impl Write for TerminalWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            TerminalWriter::Stdout(s) => s.write(buf),
            #[cfg(unix)]
            TerminalWriter::Tty(f) => f.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            TerminalWriter::Stdout(s) => s.flush(),
            #[cfg(unix)]
            TerminalWriter::Tty(f) => f.flush(),
        }
    }
}

const INLINE_HEIGHT: u16 = 12;

struct App {
    all_entries: Vec<ClipEntry>,
    filtered: Vec<usize>,
    list_state: ListState,
    query: String,
}

impl App {
    fn new(entries: Vec<ClipEntry>) -> Self {
        let n = entries.len();
        let filtered: Vec<usize> = (0..n).collect();
        let mut list_state = ListState::default();
        if n > 0 {
            list_state.select(Some(0));
        }
        Self {
            all_entries: entries,
            filtered,
            list_state,
            query: String::new(),
        }
    }

    fn apply_filter(&mut self) {
        if self.query.is_empty() {
            self.filtered = (0..self.all_entries.len()).collect();
        } else {
            let matcher = SkimMatcherV2::default();
            let mut scored: Vec<(i64, usize)> = self
                .all_entries
                .iter()
                .enumerate()
                .filter_map(|(i, e)| {
                    matcher
                        .fuzzy_match(&e.text, &self.query)
                        .map(|score| (score, i))
                })
                .collect();
            scored.sort_by(|a, b| b.0.cmp(&a.0));
            self.filtered = scored.into_iter().map(|(_, i)| i).collect();
        }

        self.list_state.select(if self.filtered.is_empty() {
            None
        } else {
            Some(0)
        });
    }

    fn selected_entry(&self) -> Option<&ClipEntry> {
        let entry_idx = *self.filtered.get(self.list_state.selected()?)?;
        self.all_entries.get(entry_idx)
    }

    fn move_prev(&mut self) {
        if let Some(i) = self.list_state.selected() {
            if i > 0 {
                self.list_state.select(Some(i - 1));
            }
        }
    }

    fn move_next(&mut self) {
        if let Some(i) = self.list_state.selected() {
            if i + 1 < self.filtered.len() {
                self.list_state.select(Some(i + 1));
            }
        }
    }

    fn select_by_digit(&mut self, digit: u32) -> Option<&ClipEntry> {
        let idx = if digit == 0 {
            self.filtered.len().saturating_sub(1)
        } else {
            (digit as usize).saturating_sub(1)
        };
        if idx < self.filtered.len() {
            self.list_state.select(Some(idx));
            self.all_entries.get(self.filtered[idx])
        } else {
            None
        }
    }
}

fn render(f: &mut ratatui::Frame, app: &mut App) {
    let area = f.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(0)])
        .split(area);

    let search_input = Line::from(vec![
        Span::styled(
            "> ",
            Style::default()
                .fg(Color::Blue)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(app.query.as_str(), Style::default().fg(Color::White)),
        Span::styled("_", Style::default().fg(Color::DarkGray)),
    ]);
    f.render_widget(Paragraph::new(search_input), chunks[0]);

    let items: Vec<ListItem> = app
        .filtered
        .iter()
        .enumerate()
        .map(|(display_idx, &entry_idx)| {
            let entry = &app.all_entries[entry_idx];

            let number = if display_idx < 9 {
                (display_idx + 1).to_string()
            } else if display_idx == 9 {
                "0".to_string()
            } else {
                " ".to_string()
            };

            let preview: String = entry
                .text
                .lines()
                .next()
                .unwrap_or("")
                .chars()
                .take(120)
                .collect();

            Line::from(vec![
                Span::styled(
                    format!(" {number} "),
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(preview),
            ])
            .into()
        })
        .collect();

    let count = app.filtered.len();
    let total = app.all_entries.len();

    let list = List::new(items)
        .block(Block::default().title(Span::styled(
            format!(" clipboard history  {count}/{total} "),
            Style::default().fg(Color::DarkGray),
        )))
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");

    f.render_stateful_widget(list, chunks[1], &mut app.list_state);
}

pub fn run(entries: &[ClipEntry]) -> anyhow::Result<Option<String>> {
    if entries.is_empty() {
        eprintln!("No clipboard history yet. Run `ch daemon` to start capturing.");
        return Ok(None);
    }

    let writer = TerminalWriter::new()?;
    let stdout_is_tty = writer.is_stdout();

    enable_raw_mode()?;

    let viewport = if stdout_is_tty {
        Viewport::Inline(INLINE_HEIGHT)
    } else {
        Viewport::Fullscreen
    };

    let backend = CrosstermBackend::new(writer);
    let mut terminal = Terminal::with_options(backend, TerminalOptions { viewport })?;
    terminal.clear()?;

    let mut app = App::new(entries.to_vec());
    let mut result: Option<String> = None;

    loop {
        terminal.draw(|f| render(f, &mut app))?;

        let event = event::read()?;
        let Event::Key(key) = event else { continue };
        if key.kind != KeyEventKind::Press {
            continue;
        }

        match key.code {
            KeyCode::Esc => break,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
            KeyCode::Char('p') if key.modifiers.contains(KeyModifiers::CONTROL) => app.move_prev(),
            KeyCode::Char('n') if key.modifiers.contains(KeyModifiers::CONTROL) => app.move_next(),
            KeyCode::Up => app.move_prev(),
            KeyCode::Down => app.move_next(),
            KeyCode::Enter => {
                result = app.selected_entry().map(|e| e.text.clone());
                break;
            }
            KeyCode::Char(c) if c.is_ascii_digit() && app.query.is_empty() => {
                if let Some(digit) = c.to_digit(10) {
                    if let Some(entry) = app.select_by_digit(digit) {
                        result = Some(entry.text.clone());
                        break;
                    }
                }
            }
            KeyCode::Backspace => {
                app.query.pop();
                app.apply_filter();
            }
            KeyCode::Char(c) => {
                app.query.push(c);
                app.apply_filter();
            }
            _ => {}
        }
    }

    if stdout_is_tty {
        terminal.clear()?;
    }

    disable_raw_mode()?;
    drop(terminal);

    Ok(result)
}
