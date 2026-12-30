use std::time::Instant;

use anyhow::Result;
use fuzzy_matcher::{FuzzyMatcher, skim::SkimMatcherV2};
use ratatui::widgets::ListState;

use super::sorting::SortMode;
use crate::db::{Database, Note};

pub struct SearchState {
	pub query:         String,
	pub input_buffer:  String,
	pub match_indices: Vec<Vec<usize>>,
	matcher:           SkimMatcherV2,
	last_refresh:      Instant,
}

impl Default for SearchState {
	fn default() -> Self {
		Self {
			query:         String::new(),
			input_buffer:  String::new(),
			match_indices: Vec::new(),
			matcher:       SkimMatcherV2::default(),
			last_refresh:  Instant::now(),
		}
	}
}

impl SearchState {
	pub fn is_active(&self) -> bool { !self.query.is_empty() }

	pub fn clear(&mut self) {
		self.query.clear();
		self.input_buffer.clear();
		self.match_indices.clear();
	}

	pub fn mark_refreshed(&mut self) { self.last_refresh = Instant::now(); }

	pub fn refresh_notes(
		&mut self,
		db: &Database,
		sort_mode: SortMode,
		list_state: &mut ListState,
		preview_scroll: &mut u16,
	) -> Result<Vec<Note>> {
		let current_index = list_state.selected();
		let all_notes = db.list_notes()?;

		let notes = if self.query.is_empty() {
			self.match_indices.clear();
			let mut notes = all_notes;
			sort_mode.sort_notes(&mut notes);
			notes
		} else {
			let mut scored: Vec<_> = all_notes
				.into_iter()
				.filter_map(|note| {
					let title_result = self.matcher.fuzzy_indices(&note.title, &self.query);
					let content_result = self.matcher.fuzzy_match(&note.content, &self.query);

					match (title_result, content_result) {
						(Some((t_score, indices)), Some(c_score)) => Some((note, t_score + c_score, indices)),
						(Some((score, indices)), None) => Some((note, score, indices)),
						(None, Some(score)) => Some((note, score, vec![])),
						(None, None) => None,
					}
				})
				.collect();

			scored.sort_unstable_by_key(|item| std::cmp::Reverse(item.1));

			// Limit to top 100 results for performance
			scored.truncate(100);

			let (notes, indices): (Vec<_>, Vec<_>) = scored.into_iter().map(|(note, _, indices)| (note, indices)).unzip();

			self.match_indices = indices;
			notes
		};

		list_state.select(if notes.is_empty() {
			None
		} else {
			Some(current_index.map_or(0, |idx| idx.min(notes.len() - 1)))
		});

		*preview_scroll = 0;
		self.mark_refreshed();
		Ok(notes)
	}
}
