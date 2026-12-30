use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeybindingsConfig {
	#[serde(default = "default_quit_key")]
	pub quit:        char,
	#[serde(default = "default_new_note_key")]
	pub new_note:    char,
	#[serde(default = "default_delete_key")]
	pub delete:      char,
	#[serde(default = "default_edit_key")]
	pub edit:        char,
	#[serde(default = "default_search_key")]
	pub search:      char,
	#[serde(default = "default_export_key")]
	pub export:      char,
	#[serde(default = "default_sort_key")]
	pub sort:        char,
	#[serde(default = "default_goto_top_key")]
	pub goto_top:    char,
	#[serde(default = "default_goto_bottom_key")]
	pub goto_bottom: char,
	#[serde(default = "default_move_down_key")]
	pub move_down:   char,
	#[serde(default = "default_move_up_key")]
	pub move_up:     char,
}

const fn default_quit_key() -> char { 'q' }

const fn default_new_note_key() -> char { 'n' }

const fn default_delete_key() -> char { 'd' }

const fn default_edit_key() -> char { 'e' }

const fn default_search_key() -> char { '/' }

const fn default_export_key() -> char { 'x' }

const fn default_sort_key() -> char { 's' }

const fn default_goto_top_key() -> char { 'g' }

const fn default_goto_bottom_key() -> char { 'G' }

const fn default_move_down_key() -> char { 'j' }

const fn default_move_up_key() -> char { 'k' }

impl Default for KeybindingsConfig {
	fn default() -> Self {
		Self {
			quit:        default_quit_key(),
			new_note:    default_new_note_key(),
			delete:      default_delete_key(),
			edit:        default_edit_key(),
			search:      default_search_key(),
			export:      default_export_key(),
			sort:        default_sort_key(),
			goto_top:    default_goto_top_key(),
			goto_bottom: default_goto_bottom_key(),
			move_down:   default_move_down_key(),
			move_up:     default_move_up_key(),
		}
	}
}
