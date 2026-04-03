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

    pub fn select_by_digit(&mut self, digit: u32) -> Option<&ClipEntry> {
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
