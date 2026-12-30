mod input;
mod navigation;
mod search;
mod selection;
mod sorting;

use std::time::Instant;

use anyhow::Result;
use ratatui::widgets::ListState;
pub use search::SearchState;
pub use selection::SelectionState;
pub use sorting::SortMode;

use crate::{config::Config, db::{Database, Note}, tui::markdown_cache::MarkdownCache};

#[derive(PartialEq, Eq)]
pub enum Screen {
	List,
	SearchMode,
}

pub struct App {
	pub db:             Database,
	pub config:         Config,
	pub screen:         Screen,
	pub notes:          Vec<Note>,
	pub list_state:     ListState,
	pub message:        Option<String>,
	pub needs_clear:    bool,
	pub preview_scroll: u16,
	pub sort_mode:      SortMode,
	pub help_expanded:  bool,
	pub search:         SearchState,
	pub selection:      SelectionState,
	pub markdown_cache: MarkdownCache,
	message_timestamp:  Option<Instant>,
	cached_help_text:   Option<(usize, String)>, // (selection_count, help_text)
}

impl App {
	pub fn new(db: Database, config: Config) -> Result<Self> {
		let notes = db.list_notes()?;
		let mut list_state = ListState::default();
		if !notes.is_empty() {
			list_state.select(Some(0));
		}

		Ok(Self {
			db,
			config,
			screen: Screen::List,
			notes,
			list_state,
			message: None,
			message_timestamp: None,
			needs_clear: false,
			preview_scroll: 0,
			sort_mode: SortMode::UpdatedDesc,
			help_expanded: false,
			search: SearchState::default(),
			selection: SelectionState::default(),
			markdown_cache: MarkdownCache::default(),
			cached_help_text: None,
		})
	}

	pub fn set_message(&mut self, msg: impl Into<String>) {
		self.message = Some(msg.into());
		self.message_timestamp = Some(Instant::now());
	}

	pub fn get_help_text(&mut self) -> String {
		let selection_count = self.selection.len();

		// Check if cache is valid
		if let Some((cached_count, ref text)) = self.cached_help_text
			&& cached_count == selection_count
		{
			return text.clone();
		}

		// Regenerate help text
		let kb = &self.config.keybindings;
		let batch_ops = if !self.selection.is_empty() {
			format!("⇧D delete ({})  ⇧X export ({})  ⇧C clear", selection_count, selection_count)
		} else {
			"SPC select  ⇧A all  ⇧C clear".to_string()
		};

		let help_text = format!(
			"{}/{} navigate  {}/{} top/bot  ^j/k scroll • {} new  {} edit  {} delete  {} search  {} sort  {} export • {} • {} quit  ESC cancel",
			kb.move_down,
			kb.move_up,
			kb.goto_top,
			kb.goto_bottom,
			kb.new_note,
			kb.edit,
			kb.delete,
			kb.search,
			kb.sort,
			kb.export,
			batch_ops,
			kb.quit
		);

		self.cached_help_text = Some((selection_count, help_text.clone()));
		help_text
	}

	pub fn tick_message(&mut self) {
		if let Some(timestamp) = self.message_timestamp
			&& timestamp.elapsed().as_secs() >= self.config.ui.message_duration_secs
		{
			self.message = None;
			self.message_timestamp = None;
		}
	}

	pub fn get_selected_note(&self) -> Option<&Note> { self.list_state.selected().and_then(|i| self.notes.get(i)) }

	pub fn is_note_selected(&self, note_id: i64) -> bool { self.selection.contains(note_id) }

	fn refresh_notes(&mut self) -> Result<()> {
		self.notes = self.search.refresh_notes(&self.db, self.sort_mode, &mut self.list_state, &mut self.preview_scroll)?;
		Ok(())
	}

	fn navigate(&mut self, down: bool) {
		selection::navigate_list(&mut self.list_state, &self.notes, &mut self.preview_scroll, down);
	}

	fn scroll_preview(&mut self, down: bool) {
		if let Some(note) = self.get_selected_note() {
			let content_height = navigation::get_preview_content_height(note, &self.config.ui);
			navigation::scroll_preview(&mut self.preview_scroll, down, content_height, &self.config.ui);
		}
	}
}
