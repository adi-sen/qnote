use std::collections::HashMap;

use anyhow::Result;
use qnote::{config::DatabaseConfig, db::{Database, Note}};
use tempfile::NamedTempFile;

fn create_test_db() -> Result<(Database, NamedTempFile)> {
	// Use in-memory database for tests to avoid FTS5 corruption issues with temp
	// files
	let config = DatabaseConfig::default();
	let db = Database::new(":memory:", &config)?;
	// Return a dummy temp file to maintain the same interface
	let temp_file = NamedTempFile::new()?;
	Ok((db, temp_file))
}

#[test]
fn test_add_note() -> Result<()> {
	let (db, _temp) = create_test_db()?;

	let note = Note::new("Test Note".to_string(), "Test content".to_string(), vec!["test".to_string()]);
	let id = db.create_note(&note)?;

	assert!(id > 0);

	let retrieved = db.get_note(id)?;
	assert!(retrieved.is_some());
	let retrieved = retrieved.unwrap();
	assert_eq!(retrieved.title, "Test Note");
	assert_eq!(retrieved.content, "Test content");
	assert_eq!(retrieved.tags, vec!["test"]);

	Ok(())
}

#[test]
fn test_list_notes() -> Result<()> {
	let (db, _temp) = create_test_db()?;

	let note1 = Note::new("Note 1".to_string(), "Content 1".to_string(), vec![]);
	let note2 = Note::new("Note 2".to_string(), "Content 2".to_string(), vec![]);

	db.create_note(&note1)?;
	db.create_note(&note2)?;

	let notes = db.list_notes()?;
	assert_eq!(notes.len(), 2);

	Ok(())
}

#[test]
fn test_search_notes() -> Result<()> {
	let (db, _temp) = create_test_db()?;

	let note1 = Note::new("Rust Programming".to_string(), "Learn Rust".to_string(), vec![]);
	let note2 = Note::new("Python Guide".to_string(), "Learn Python".to_string(), vec![]);

	db.create_note(&note1)?;
	db.create_note(&note2)?;

	let results = db.search_notes("Rust")?;
	assert_eq!(results.len(), 1);
	assert_eq!(results[0].title, "Rust Programming");

	Ok(())
}

#[test]
fn test_delete_note() -> Result<()> {
	let (db, _temp) = create_test_db()?;

	let note = Note::new("To Delete".to_string(), "Delete me".to_string(), vec![]);
	let id = db.create_note(&note)?;

	db.delete_note(id)?;

	let retrieved = db.get_note(id)?;
	assert!(retrieved.is_none());

	Ok(())
}

#[test]
fn test_update_note() -> Result<()> {
	let (db, _temp) = create_test_db()?;

	let note = Note::new("Original".to_string(), "Original content".to_string(), vec![]);
	let id = db.create_note(&note)?;

	let tags = vec!["updated".to_string()];
	db.update_note(id, "Updated", "Updated content", &tags, &HashMap::new())?;

	let updated = db.get_note(id)?.unwrap();
	assert_eq!(updated.title, "Updated");
	assert_eq!(updated.content, "Updated content");
	assert_eq!(updated.tags, vec!["updated"]);

	Ok(())
}

#[test]
fn test_notes_with_metadata() -> Result<()> {
	let (db, _temp) = create_test_db()?;

	let mut metadata = HashMap::new();
	metadata.insert("time".to_string(), "2h".to_string());
	metadata.insert("priority".to_string(), "high".to_string());

	let note = Note::with_metadata("Task".to_string(), "Complete task".to_string(), vec!["work".to_string()], metadata);
	let id = db.create_note(&note)?;

	let retrieved = db.get_note(id)?.unwrap();
	assert_eq!(retrieved.metadata.get("time"), Some(&"2h".to_string()));
	assert_eq!(retrieved.metadata.get("priority"), Some(&"high".to_string()));

	Ok(())
}

#[test]
fn test_notes_with_multiple_tags() -> Result<()> {
	let (db, _temp) = create_test_db()?;

	let tags = vec!["rust".to_string(), "programming".to_string(), "tutorial".to_string()];
	let note = Note::new("Rust Tutorial".to_string(), "Learn Rust programming".to_string(), tags.clone());
	let id = db.create_note(&note)?;

	let retrieved = db.get_note(id)?.unwrap();
	assert_eq!(retrieved.tags, tags);

	Ok(())
}

#[test]
fn test_backup_and_restore() -> Result<()> {
	let (mut db, _temp) = create_test_db()?;
	let backup_file = NamedTempFile::new()?;

	let note = Note::new("Backup Test".to_string(), "Test content".to_string(), vec![]);
	let id = db.create_note(&note)?;

	db.backup(backup_file.path().to_str().unwrap())?;

	db.delete_note(id)?;
	assert!(db.get_note(id)?.is_none());

	db.restore(backup_file.path().to_str().unwrap())?;

	let restored = db.get_note(id)?;
	assert!(restored.is_some());
	assert_eq!(restored.unwrap().title, "Backup Test");

	Ok(())
}

#[test]
fn test_empty_search_returns_all() -> Result<()> {
	let (db, _temp) = create_test_db()?;

	let note1 = Note::new("Note 1".to_string(), "Content 1".to_string(), vec![]);
	let note2 = Note::new("Note 2".to_string(), "Content 2".to_string(), vec![]);

	db.create_note(&note1)?;
	db.create_note(&note2)?;

	let results = db.search_notes("")?;
	assert_eq!(results.len(), 2);

	Ok(())
}

#[test]
fn test_search_by_tag() -> Result<()> {
	let (db, _temp) = create_test_db()?;

	let note1 = Note::new("Note 1".to_string(), "Content".to_string(), vec!["important".to_string()]);
	let note2 = Note::new("Note 2".to_string(), "Content".to_string(), vec!["casual".to_string()]);

	db.create_note(&note1)?;
	db.create_note(&note2)?;

	let results = db.search_notes("important")?;
	assert_eq!(results.len(), 1);
	assert_eq!(results[0].tags, vec!["important"]);

	Ok(())
}

#[test]
fn test_search_by_metadata() -> Result<()> {
	let (db, _temp) = create_test_db()?;

	let mut metadata1 = HashMap::new();
	metadata1.insert("status".to_string(), "done".to_string());

	let mut metadata2 = HashMap::new();
	metadata2.insert("status".to_string(), "pending".to_string());

	let note1 = Note::with_metadata("Task 1".to_string(), "Content".to_string(), vec![], metadata1);
	let note2 = Note::with_metadata("Task 2".to_string(), "Content".to_string(), vec![], metadata2);

	db.create_note(&note1)?;
	db.create_note(&note2)?;

	let results = db.search_notes("done")?;
	assert_eq!(results.len(), 1);

	Ok(())
}

#[test]
fn test_case_insensitive_search() -> Result<()> {
	let (db, _temp) = create_test_db()?;

	let note = Note::new("UPPERCASE TITLE".to_string(), "lowercase content".to_string(), vec![]);
	db.create_note(&note)?;

	let results1 = db.search_notes("uppercase")?;
	let results2 = db.search_notes("UPPERCASE")?;
	let results3 = db.search_notes("UpPeRcAsE")?;

	assert_eq!(results1.len(), 1);
	assert_eq!(results2.len(), 1);
	assert_eq!(results3.len(), 1);

	Ok(())
}

#[test]
fn test_special_characters_in_content() -> Result<()> {
	let (db, _temp) = create_test_db()?;

	let special_content = "Special chars: !@#$%^&*()_+-=[]{}|;':\",./<>?";
	let note = Note::new("Special".to_string(), special_content.to_string(), vec![]);
	let id = db.create_note(&note)?;

	let retrieved = db.get_note(id)?.unwrap();
	assert_eq!(retrieved.content, special_content);

	Ok(())
}

#[test]
fn test_unicode_content() -> Result<()> {
	let (db, _temp) = create_test_db()?;

	let unicode_content = "Unicode: 你好 مرحبا שלום привет 🚀🎉";
	let note = Note::new("Unicode Test".to_string(), unicode_content.to_string(), vec![]);
	let id = db.create_note(&note)?;

	let retrieved = db.get_note(id)?.unwrap();
	assert_eq!(retrieved.content, unicode_content);

	Ok(())
}
