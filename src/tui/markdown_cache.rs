use std::num::NonZeroUsize;

use lru::LruCache;
use ratatui::text::Line;

pub struct MarkdownCache {
	cache: LruCache<(i64, i64), Vec<Line<'static>>>,
}

impl MarkdownCache {
	pub fn new(capacity: usize) -> Self {
		let capacity = NonZeroUsize::new(capacity).unwrap_or(NonZeroUsize::MIN);
		Self { cache: LruCache::new(capacity) }
	}

	pub fn get_or_render<F>(&mut self, key: (i64, i64), render_fn: F) -> &[Line<'static>]
	where
		F: FnOnce() -> Vec<Line<'static>>,
	{
		if !self.cache.contains(&key) {
			let lines = render_fn();
			self.cache.put(key, lines);
		}
		self.cache.get(&key).unwrap()
	}
}

impl Default for MarkdownCache {
	fn default() -> Self {
		Self::new(10) // Cache up to 10 rendered notes
	}
}
