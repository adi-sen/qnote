use std::collections::HashMap;

use qnote::{Database, Note, config::DatabaseConfig};

fn create_test_db() -> Database {
	let config = DatabaseConfig::default();
	Database::new(":memory:", &config).unwrap()
}

#[test]
fn test_create_and_retrieve_note() {
	let db = create_test_db();
	let note = Note::new("Test Note".to_string(), "Test content".to_string(), vec!["tag1".to_string()]);
	let id = db.create_note(&note).unwrap();
	assert!(id > 0);

	let retrieved = db.get_note(id).unwrap().unwrap();
	assert_eq!(retrieved.title, "Test Note");
	assert_eq!(retrieved.content, "Test content");
	assert_eq!(retrieved.tags, vec!["tag1"]);
}

#[test]
fn test_create_note_with_metadata() {
	let db = create_test_db();
	let mut metadata = HashMap::new();
	metadata.insert("time".to_string(), "2h".to_string());
	metadata.insert("status".to_string(), "done".to_string());

	let note = Note::with_metadata(
		"Bug Fix".to_string(),
		"Fixed auth issue".to_string(),
		vec!["work".to_string()],
		metadata.clone(),
	);
	let id = db.create_note(&note).unwrap();

	let retrieved = db.get_note(id).unwrap().unwrap();
	assert_eq!(retrieved.metadata.get("time"), Some(&"2h".to_string()));
	assert_eq!(retrieved.metadata.get("status"), Some(&"done".to_string()));
}

#[test]
fn test_update_note() {
	let db = create_test_db();
	let note = Note::new("Original".to_string(), "Original content".to_string(), vec![]);
	let id = db.create_note(&note).unwrap();

	let mut new_metadata = HashMap::new();
	new_metadata.insert("priority".to_string(), "high".to_string());

	db.update_note(id, "Updated", "Updated content", &["newtag".to_string()], &new_metadata).unwrap();

	let updated = db.get_note(id).unwrap().unwrap();
	assert_eq!(updated.title, "Updated");
	assert_eq!(updated.content, "Updated content");
	assert_eq!(updated.tags, vec!["newtag"]);
	assert_eq!(updated.metadata.get("priority"), Some(&"high".to_string()));
}

#[test]
fn test_delete_note() {
	let db = create_test_db();
	let note = Note::new("To Delete".to_string(), "Content".to_string(), vec![]);
	let id = db.create_note(&note).unwrap();

	assert!(db.get_note(id).unwrap().is_some());
	db.delete_note(id).unwrap();
	assert!(db.get_note(id).unwrap().is_none());
}

#[test]
fn test_list_notes() {
	let db = create_test_db();
	db.create_note(&Note::new("Note 1".to_string(), "Content 1".to_string(), vec![])).unwrap();
	db.create_note(&Note::new("Note 2".to_string(), "Content 2".to_string(), vec![])).unwrap();
	db.create_note(&Note::new("Note 3".to_string(), "Content 3".to_string(), vec![])).unwrap();

	let notes = db.list_notes().unwrap();
	assert_eq!(notes.len(), 3);
	// Should be ordered by updated_at DESC, so newest first
	assert_eq!(notes[0].title, "Note 3");
}

#[test]
fn test_search_notes() {
	let db = create_test_db();
	db.create_note(&Note::new("Rust Tutorial".to_string(), "Learn Rust".to_string(), vec![])).unwrap();
	db.create_note(&Note::new("Python Guide".to_string(), "Learn Python".to_string(), vec![])).unwrap();
	db.create_note(&Note::new("Rust Advanced".to_string(), "Advanced Rust".to_string(), vec![])).unwrap();

	let results = db.search_notes("Rust").unwrap();
	assert_eq!(results.len(), 2);
}

#[test]
fn test_search_by_tag() {
	let db = create_test_db();
	db.create_note(&Note::new("Note 1".to_string(), "Content".to_string(), vec!["work".to_string()])).unwrap();
	db.create_note(&Note::new("Note 2".to_string(), "Content".to_string(), vec!["personal".to_string()])).unwrap();

	let results = db.search_notes("work").unwrap();
	assert_eq!(results.len(), 1);
	assert_eq!(results[0].title, "Note 1");
}

#[test]
fn test_search_by_metadata() {
	let db = create_test_db();
	let mut metadata = HashMap::new();
	metadata.insert("status".to_string(), "done".to_string());

	db.create_note(&Note::with_metadata("Completed Task".to_string(), "Task content".to_string(), vec![], metadata))
		.unwrap();
	db.create_note(&Note::new("Other Task".to_string(), "Other content".to_string(), vec![])).unwrap();

	let results = db.search_notes("done").unwrap();
	assert_eq!(results.len(), 1);
	assert_eq!(results[0].title, "Completed Task");
}

#[test]
fn test_empty_search_returns_all() {
	let db = create_test_db();
	db.create_note(&Note::new("Note 1".to_string(), "Content".to_string(), vec![])).unwrap();
	db.create_note(&Note::new("Note 2".to_string(), "Content".to_string(), vec![])).unwrap();

	let results = db.search_notes("").unwrap();
	assert_eq!(results.len(), 2);
}

#[test]
fn test_backup_and_restore() {
	use std::fs;

	let db = create_test_db();
	db.create_note(&Note::new("Original Note".to_string(), "Content".to_string(), vec![])).unwrap();

	let backup_path = "test_backup.db";
	db.backup(backup_path).unwrap();

	// Verify backup file exists
	assert!(std::path::Path::new(backup_path).exists());

	// Create new database and restore
	let mut db2 = create_test_db();
	db2.restore(backup_path).unwrap();

	let notes = db2.list_notes().unwrap();
	assert_eq!(notes.len(), 1);
	assert_eq!(notes[0].title, "Original Note");

	// Cleanup
	let _ = fs::remove_file(backup_path);
}

#[test]
fn test_note_timestamps() {
	let db = create_test_db();
	let note = Note::new("Test".to_string(), "Content".to_string(), vec![]);
	let created_at = note.created_at;

	let id = db.create_note(&note).unwrap();
	let retrieved = db.get_note(id).unwrap().unwrap();

	// Created and updated should be the same initially
	assert_eq!(retrieved.created_at.unix_timestamp(), created_at.unix_timestamp());
	assert_eq!(retrieved.updated_at.unix_timestamp(), created_at.unix_timestamp());

	// Update should change updated_at
	std::thread::sleep(std::time::Duration::from_millis(10));
	db.update_note(id, "Test", "Updated content", &[], &HashMap::new()).unwrap();

	let updated = db.get_note(id).unwrap().unwrap();
	assert_eq!(updated.created_at.unix_timestamp(), created_at.unix_timestamp());
	assert!(updated.updated_at > updated.created_at);
}

#[test]
fn test_multiple_tags() {
	let db = create_test_db();
	let tags = vec!["tag1".to_string(), "tag2".to_string(), "tag3".to_string()];
	let note = Note::new("Multi Tag".to_string(), "Content".to_string(), tags.clone());
	let id = db.create_note(&note).unwrap();

	let retrieved = db.get_note(id).unwrap().unwrap();
	assert_eq!(retrieved.tags, tags);
}

#[test]
fn test_empty_content() {
	let db = create_test_db();
	let note = Note::new("Empty Content".to_string(), "".to_string(), vec![]);
	let id = db.create_note(&note).unwrap();

	let retrieved = db.get_note(id).unwrap().unwrap();
	assert_eq!(retrieved.content, "");
}

#[test]
fn test_special_characters() {
	let db = create_test_db();
	let note = Note::new("Special: @#$%".to_string(), "Content with 'quotes' and \"double quotes\"".to_string(), vec![]);
	let id = db.create_note(&note).unwrap();

	let retrieved = db.get_note(id).unwrap().unwrap();
	assert_eq!(retrieved.title, "Special: @#$%");
	assert!(retrieved.content.contains("'quotes'"));
}
