use std::time::Instant;

use qnote::{Database, DatabaseConfig, Note, tui::App};

// Run explicitly in release mode; this fixture never accesses a user's notes.
#[test]
#[ignore]
fn synthetic_search_baseline() {
	let db = Database::new(":memory:", &DatabaseConfig::default()).unwrap();
	for i in 0..3_000 {
		let content = format!("{} synthetic content {i}", "alpha beta gamma delta epsilon ".repeat(16));
		let note = Note::new(format!("Synthetic note {i}"), content, vec![]);
		db.create_note(&note).unwrap();
	}
	let mut app = App::new(db, Default::default()).unwrap();
	for query in ["a", "alpha", "synthetic", "xyz"] {
		app.search.query = query.to_string();
		let mut samples = Vec::new();
		for _ in 0..6 {
			let start = Instant::now();
			let notes =
				app.search.refresh_notes(&app.db, app.sort_mode, &mut app.list_state, &mut app.preview_scroll).unwrap();
			std::hint::black_box(notes);
			samples.push(start.elapsed());
		}
		samples.remove(0);
		samples.sort();
		println!("query={query:?} median={:?} samples={samples:?}", samples[2]);
	}
}
