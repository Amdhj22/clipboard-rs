use fuzzy_matcher::{skim::SkimMatcherV2, FuzzyMatcher};
use ratatui::widgets::ListState;

use crate::models::ClipEntry;

pub struct App {
    pub all_entries: Vec<ClipEntry>,
    pub filtered: Vec<usize>,
    pub list_state: ListState,
    pub query: String,
}

impl App {
    pub fn new(entries: Vec<ClipEntry>) -> Self {
        let n = entries.len();
        let filtered = (0..n).collect();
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

    pub fn apply_filter(&mut self) {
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

    pub fn selected_entry(&self) -> Option<&ClipEntry> {
        let entry_idx = *self.filtered.get(self.list_state.selected()?)?;
        self.all_entries.get(entry_idx)
    }

    pub fn move_prev(&mut self) {
        if let Some(i) = self.list_state.selected() {
            if i > 0 {
                self.list_state.select(Some(i - 1));
            }
        }
    }

    pub fn move_next(&mut self) {
        if let Some(i) = self.list_state.selected() {
            if i + 1 < self.filtered.len() {
                self.list_state.select(Some(i + 1));
            }
        }
    }

    /// Quick-select numbers count down from the cursor like vim line motions:
    /// `1` = cursor + 1, `2` = cursor + 2, …, `9` = cursor + 9, `0` = cursor + 10.
    /// The cursor itself is reached with Enter.
    pub fn select_by_digit(&mut self, digit: u32) -> Option<&ClipEntry> {
        let cursor = self.list_state.selected()?;
        let offset = if digit == 0 { 10 } else { digit as usize };
        let idx = cursor + offset;
        if idx < self.filtered.len() {
            self.list_state.select(Some(idx));
            self.all_entries.get(self.filtered[idx])
        } else {
            None
        }
    }

    /// Quick-select digit shown next to a given display row, if any.
    /// `1..=9` for rows 1..=9 below the cursor, `0` for the 10th row below.
    /// Returns `None` for the cursor row itself and anything outside that band.
    pub fn quick_select_label(&self, display_idx: usize) -> Option<char> {
        let cursor = self.list_state.selected()?;
        let offset = display_idx.checked_sub(cursor + 1)?;
        match offset {
            0..=8 => char::from_digit(offset as u32 + 1, 10),
            9 => Some('0'),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app_with(n: usize) -> App {
        let entries = (0..n)
            .map(|i| ClipEntry {
                text: format!("entry-{i}"),
                timestamp: 0,
            })
            .collect();
        App::new(entries)
    }

    #[test]
    fn cursor_row_has_no_digit() {
        let app = app_with(15);
        assert_eq!(app.quick_select_label(0), None);
    }

    #[test]
    fn digits_count_down_from_cursor() {
        let app = app_with(15); // cursor defaults to 0
        assert_eq!(app.quick_select_label(1), Some('1'));
        assert_eq!(app.quick_select_label(9), Some('9'));
        assert_eq!(app.quick_select_label(10), Some('0'));
        assert_eq!(app.quick_select_label(11), None);
    }

    #[test]
    fn digits_follow_cursor_after_moving() {
        let mut app = app_with(25);
        app.list_state.select(Some(5));
        assert_eq!(app.quick_select_label(5), None); // cursor itself
        assert_eq!(app.quick_select_label(6), Some('1'));
        assert_eq!(app.quick_select_label(15), Some('0'));
        assert_eq!(app.quick_select_label(4), None); // above cursor
    }

    #[test]
    fn digit_1_jumps_one_below_cursor() {
        let mut app = app_with(15);
        app.list_state.select(Some(3));
        let entry = app.select_by_digit(1).unwrap();
        assert_eq!(entry.text, "entry-4");
        assert_eq!(app.list_state.selected(), Some(4));
    }

    #[test]
    fn digit_0_jumps_ten_below_cursor() {
        let mut app = app_with(25);
        app.list_state.select(Some(3));
        let entry = app.select_by_digit(0).unwrap();
        assert_eq!(entry.text, "entry-13");
    }

    #[test]
    fn digit_past_end_is_noop() {
        let mut app = app_with(5);
        app.list_state.select(Some(2));
        // 2 + 5 = 7, out of bounds — no selection change.
        assert!(app.select_by_digit(5).is_none());
        assert_eq!(app.list_state.selected(), Some(2));
    }
}
