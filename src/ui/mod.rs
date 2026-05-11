mod app;
mod writer;

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    terminal::{disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, List, ListItem, Paragraph},
    Terminal, TerminalOptions, Viewport,
};

use app::App;
use writer::TerminalWriter;

use crate::{config::UiConfig, models::ClipEntry};

fn render(f: &mut ratatui::Frame, app: &mut App, cfg: &UiConfig) {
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
            // Vim-style relative numbering: 1..9 = N rows below the cursor,
            // 0 = 10 rows below. Cursor row and rows above it stay blank.
            let number = app
                .quick_select_label(display_idx)
                .map(|c| c.to_string())
                .unwrap_or_else(|| " ".to_string());
            let preview: String = entry
                .text
                .lines()
                .next()
                .unwrap_or("")
                .chars()
                .take(cfg.preview_width)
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

    let list = List::new(items)
        .block(Block::default().title(Span::styled(
            format!(
                " clipboard history  {}/{} ",
                app.filtered.len(),
                app.all_entries.len()
            ),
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

pub fn run(entries: &[ClipEntry], cfg: &UiConfig) -> anyhow::Result<Option<String>> {
    if entries.is_empty() {
        eprintln!("No clipboard history yet. Run `ch daemon` to start capturing.");
        return Ok(None);
    }

    let writer = TerminalWriter::new()?;
    let stdout_is_tty = writer.is_stdout();

    enable_raw_mode()?;

    let viewport = if stdout_is_tty {
        Viewport::Inline(cfg.inline_height)
    } else {
        Viewport::Fullscreen
    };

    let backend = CrosstermBackend::new(writer);
    let mut terminal = Terminal::with_options(backend, TerminalOptions { viewport })?;
    terminal.clear()?;

    let mut app = App::new(entries.to_vec());
    let mut result: Option<String> = None;

    loop {
        terminal.draw(|f| render(f, &mut app, cfg))?;

        let Event::Key(key) = event::read()? else {
            continue;
        };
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
