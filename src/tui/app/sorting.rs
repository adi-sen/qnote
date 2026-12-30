use std::cmp::Reverse;

use crate::db::Note;

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum SortMode {
	UpdatedDesc,
	UpdatedAsc,
	TitleAsc,
	TitleDesc,
	CreatedDesc,
	CreatedAsc,
}

impl SortMode {
	/// Returns the next sort mode in the cycle.
	pub const fn next(self) -> Self {
		match self {
			Self::UpdatedDesc => Self::UpdatedAsc,
			Self::UpdatedAsc => Self::TitleAsc,
			Self::TitleAsc => Self::TitleDesc,
			Self::TitleDesc => Self::CreatedDesc,
			Self::CreatedDesc => Self::CreatedAsc,
			Self::CreatedAsc => Self::UpdatedDesc,
		}
	}

	/// Returns the display name for the UI.
	pub const fn name(self) -> &'static str {
		match self {
			Self::UpdatedDesc => "Updated ↓",
			Self::UpdatedAsc => "Updated ↑",
			Self::TitleAsc => "Title A→Z",
			Self::TitleDesc => "Title Z→A",
			Self::CreatedDesc => "Created ↓",
			Self::CreatedAsc => "Created ↑",
		}
	}

	/// Sorts notes in-place according to this mode.
	pub fn sort_notes(self, notes: &mut [Note]) {
		match self {
			Self::UpdatedDesc => notes.sort_unstable_by_key(|note| Reverse(note.updated_at)),
			Self::UpdatedAsc => notes.sort_unstable_by_key(|note| note.updated_at),
			Self::TitleAsc => notes.sort_by_cached_key(|note| note.title.to_lowercase()),
			Self::TitleDesc => notes.sort_by_cached_key(|note| Reverse(note.title.to_lowercase())),
			Self::CreatedDesc => notes.sort_unstable_by_key(|note| Reverse(note.created_at)),
			Self::CreatedAsc => notes.sort_unstable_by_key(|note| note.created_at),
		}
	}
}
