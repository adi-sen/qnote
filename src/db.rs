//! SQLite database layer for note CRUD operations with full-text search.
//!
//! This module provides a robust SQLite-backed storage system for notes with:
//! - Full-text search using FTS5 virtual tables
//! - Automatic indexing and triggers for data consistency
//! - Metadata support with key-value pairs
//! - Backup and restore capabilities
//! - Configurable performance settings (WAL mode, cache size, etc.)
//!
//! # Architecture
//!
//! The database uses two main tables:
//! - `notes`: Main storage table with title, content, tags, metadata, and
//!   timestamps
//! - `notes_fts`: FTS5 virtual table for fast full-text searching
//!
//! SQLite triggers automatically keep the FTS table synchronized with the main
//! table.
//!
//! # Example
//!
//! ```no_run
//! use qnote::db::{Database, Note};
//! use qnote::config::DatabaseConfig;
//! use std::collections::HashMap;
//!
//! let config = DatabaseConfig::default();
//! let db = Database::new("notes.db", &config)?;
//!
//! // Create a note
//! let mut metadata = HashMap::new();
//! metadata.insert("priority".to_string(), "high".to_string());
//! let note = Note::with_metadata(
//!     "Meeting Notes".to_string(),
//!     "Discussed project timeline".to_string(),
//!     vec!["work".to_string(), "meetings".to_string()],
//!     metadata,
//! );
//! let id = db.create_note(&note)?;
//!
//! // Search notes
//! let results = db.search_notes("project")?;
//! # Ok::<(), anyhow::Error>(())
//! ```

use std::collections::HashMap;

use anyhow::Result;
use rusqlite::{Connection, params};
use rusqlite_migration::{M, Migrations};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::config::DatabaseConfig;

fn format_rfc3339(dt: &OffsetDateTime) -> String { dt.format(&Rfc3339).expect("RFC3339 formatting should never fail") }

/// A note with title, content, tags, metadata, and timestamps (Unix timestamps
/// in seconds).
#[derive(Debug, Clone)]
pub struct Note {
	pub metadata:   HashMap<String, String>,
	pub title:      String,
	pub content:    String,
	pub tags:       Vec<String>,
	pub id:         Option<i64>,
	pub created_at: OffsetDateTime,
	pub updated_at: OffsetDateTime,
}

impl Note {
	/// Creates a new note with current timestamp and no metadata.
	///
	/// The note ID is None until it's saved to the database.
	///
	/// # Example
	///
	/// ```
	/// use qnote::db::Note;
	///
	/// let note = Note::new(
	///     "My Note".to_string(),
	///     "Note content here".to_string(),
	///     vec!["tag1".to_string(), "tag2".to_string()],
	/// );
	/// ```
	pub fn new(title: String, content: String, tags: Vec<String>) -> Self {
		let now = OffsetDateTime::now_utc();
		Self { id: None, title, content, tags, metadata: HashMap::new(), created_at: now, updated_at: now }
	}

	/// Creates a new note with metadata and current timestamp.
	///
	/// Use this when you need to attach structured metadata like time tracking,
	/// status, priority, or custom fields.
	///
	/// # Example
	///
	/// ```
	/// use qnote::db::Note;
	/// use std::collections::HashMap;
	///
	/// let mut metadata = HashMap::new();
	/// metadata.insert("time".to_string(), "2h".to_string());
	/// metadata.insert("status".to_string(), "done".to_string());
	///
	/// let note = Note::with_metadata(
	///     "Bug Fix".to_string(),
	///     "Fixed authentication issue".to_string(),
	///     vec!["work".to_string()],
	///     metadata,
	/// );
	/// ```
	pub fn with_metadata(title: String, content: String, tags: Vec<String>, metadata: HashMap<String, String>) -> Self {
		let now = OffsetDateTime::now_utc();
		Self { id: None, title, content, tags, metadata, created_at: now, updated_at: now }
	}
}

/// SQLite database wrapper for note storage and retrieval.
#[derive(Debug)]
pub struct Database {
	conn: Connection,
}

impl Database {
	/// Opens or creates a SQLite database with configured performance settings.
	///
	/// This function:
	/// - Creates the database file if it doesn't exist
	/// - Applies performance settings (WAL mode, cache size, etc.)
	/// - Initializes schema (tables, indices, FTS, triggers)
	/// - Migrates existing databases if schema changes
	///
	/// # Arguments
	///
	/// * `path` - Database file path (use ":memory:" for in-memory database)
	/// * `config` - Database configuration settings
	///
	/// # Example
	///
	/// ```no_run
	/// use qnote::db::Database;
	/// use qnote::config::DatabaseConfig;
	///
	/// let config = DatabaseConfig::default();
	/// let db = Database::new("notes.db", &config)?;
	/// # Ok::<(), anyhow::Error>(())
	/// ```
	pub fn new(path: &str, config: &DatabaseConfig) -> Result<Self> {
		let conn = Connection::open(path)?;

		// Configure database performance settings
		conn.pragma_update(None, "journal_mode", if config.wal_mode { "WAL" } else { "DELETE" })?;
		conn.pragma_update(None, "synchronous", &config.synchronous)?;
		conn.pragma_update(None, "cache_size", config.cache_size_kb)?;
		conn.pragma_update(None, "temp_store", &config.temp_store)?;

		let mut db = Self { conn };
		db.init_schema()?;
		Ok(db)
	}

	/// Converts a database row to a Note.
	fn row_to_note(row: &rusqlite::Row<'_>) -> rusqlite::Result<Note> {
		let tags_json: String = row.get(3)?;
		let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_else(|e| {
			eprintln!("Warning: Failed to parse tags JSON: {e}");
			Vec::new()
		});

		let metadata_json: String = row.get(4)?;
		let metadata: HashMap<String, String> = serde_json::from_str(&metadata_json).unwrap_or_else(|e| {
			eprintln!("Warning: Failed to parse metadata JSON: {e}");
			HashMap::new()
		});

		let parse_datetime = |idx: usize| -> rusqlite::Result<OffsetDateTime> {
			let s: String = row.get(idx)?;
			OffsetDateTime::parse(&s, &time::format_description::well_known::Rfc3339)
				.map_err(|e| rusqlite::Error::FromSqlConversionFailure(idx, rusqlite::types::Type::Text, Box::new(e)))
		};

		Ok(Note {
			id: Some(row.get(0)?),
			title: row.get(1)?,
			content: row.get(2)?,
			tags,
			metadata,
			created_at: parse_datetime(5)?,
			updated_at: parse_datetime(6)?,
		})
	}

	/// Database migrations using rusqlite_migration
	fn migrations() -> Migrations<'static> {
		Migrations::new(vec![
			// Migration 1: Initial schema
			M::up(
				"CREATE TABLE notes (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    title TEXT NOT NULL,
                    content TEXT NOT NULL,
                    tags TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );

                CREATE INDEX idx_notes_updated_at ON notes(updated_at DESC);
                CREATE INDEX idx_notes_created_at ON notes(created_at DESC);
                CREATE INDEX idx_notes_title ON notes(title COLLATE NOCASE);",
			),
			// Migration 2: Add metadata column and FTS5
			M::up(
				"ALTER TABLE notes ADD COLUMN metadata TEXT NOT NULL DEFAULT '{}';

                CREATE VIRTUAL TABLE notes_fts USING fts5(
                    title, content, tags, metadata, content='notes', content_rowid='id'
                );

                CREATE TRIGGER notes_ai AFTER INSERT ON notes BEGIN
                    INSERT INTO notes_fts(rowid, title, content, tags, metadata)
                    VALUES (new.id, new.title, new.content, new.tags, new.metadata);
                END;

                CREATE TRIGGER notes_ad AFTER DELETE ON notes BEGIN
                    DELETE FROM notes_fts WHERE rowid = old.id;
                END;

                CREATE TRIGGER notes_au AFTER UPDATE ON notes BEGIN
                    INSERT INTO notes_fts(notes_fts, rowid, title, content, tags, metadata)
                    VALUES ('delete', old.id, old.title, old.content, old.tags, old.metadata);
                    INSERT INTO notes_fts(rowid, title, content, tags, metadata)
                    VALUES (new.id, new.title, new.content, new.tags, new.metadata);
                END;

                INSERT INTO notes_fts(rowid, title, content, tags, metadata)
                SELECT id, title, content, tags, metadata FROM notes;",
			),
		])
	}

	/// Initializes database schema with migrations (idempotent).
	fn init_schema(&mut self) -> Result<()> {
		// Get current user_version (rusqlite_migration uses this, not a table)
		let current_version: i32 = self.conn.pragma_query_value(None, "user_version", |row| row.get(0))?;

		// Check if notes table exists
		let has_notes_table = self
			.conn
			.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='notes'")
			.and_then(|mut stmt| stmt.exists([]))
			.unwrap_or(false);

		// If tables exist but user_version is 0, detect and set correct version
		if has_notes_table && current_version == 0 {
			eprintln!("Warning: Database exists without version tracking. Detecting schema version...");

			// Check if metadata column exists to determine if migration 2 has been
			// applied
			let mut has_metadata = false;
			if let Ok(mut stmt) = self.conn.prepare("PRAGMA table_info(notes)")
				&& let Ok(rows) = stmt.query_map([], |row| row.get::<_, String>(1))
			{
				has_metadata = rows.into_iter().any(|name| name.is_ok_and(|name| name == "metadata"));
			}

			// Set user_version based on whether migration 2 columns are present
			let detected_version = if has_metadata {
				2 // Migration 2 (metadata + FTS) applied
			} else {
				1 // Only first migration applied
			};

			self.conn.pragma_update(None, "user_version", detected_version)?;
			eprintln!("Set schema version to {detected_version}");
		}

		// Now run normal migration process
		let migrations = Self::migrations();
		migrations.to_latest(&mut self.conn).map_err(|e| anyhow::anyhow!("Failed to run database migrations: {e}"))?;

		Ok(())
	}

	/// Inserts a note into the database and returns its assigned ID.
	///
	/// The note is automatically indexed in the FTS table via triggers.
	///
	/// # Example
	///
	/// ```no_run
	/// # use qnote::db::{Database, Note};
	/// # use qnote::config::DatabaseConfig;
	/// # let db = Database::new(":memory:", &DatabaseConfig::default())?;
	/// let note = Note::new("Title".to_string(), "Content".to_string(), vec![]);
	/// let id = db.create_note(&note)?;
	/// println!("Created note with ID: {}", id);
	/// # Ok::<(), anyhow::Error>(())
	/// ```
	pub fn create_note(&self, note: &Note) -> Result<i64> {
		let tags_json = serde_json::to_string(&note.tags)?;
		let metadata_json = serde_json::to_string(&note.metadata)?;
		self.conn.execute(
			"INSERT INTO notes (title, content, tags, metadata, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
			params![
				&note.title,
				&note.content,
				&tags_json,
				&metadata_json,
				&format_rfc3339(&note.created_at),
				&format_rfc3339(&note.updated_at)
			],
		)?;
		Ok(self.conn.last_insert_rowid())
	}

	/// Retrieves a note by its ID.
	///
	/// Returns None if no note exists with the given ID.
	///
	/// # Example
	///
	/// ```no_run
	/// # use qnote::db::{Database, Note};
	/// # use qnote::config::DatabaseConfig;
	/// # let db = Database::new(":memory:", &DatabaseConfig::default())?;
	/// if let Some(note) = db.get_note(42)? {
	///     println!("Found: {}", note.title);
	/// } else {
	///     println!("Note not found");
	/// }
	/// # Ok::<(), anyhow::Error>(())
	/// ```
	pub fn get_note(&self, id: i64) -> Result<Option<Note>> {
		let mut stmt = self
			.conn
			.prepare("SELECT id, title, content, tags, metadata, created_at, updated_at FROM notes WHERE id = ?1")?;

		match stmt.query_row(params![id], Self::row_to_note) {
			Ok(note) => Ok(Some(note)),
			Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
			Err(e) => Err(e.into()),
		}
	}

	/// Returns all notes ordered by most recently updated first.
	///
	/// # Example
	///
	/// ```no_run
	/// # use qnote::db::{Database, Note};
	/// # use qnote::config::DatabaseConfig;
	/// # let db = Database::new(":memory:", &DatabaseConfig::default())?;
	/// let notes = db.list_notes()?;
	/// for note in notes {
	///     println!("{}: {}", note.id.unwrap(), note.title);
	/// }
	/// # Ok::<(), anyhow::Error>(())
	/// ```
	pub fn list_notes(&self) -> Result<Vec<Note>> {
		let mut stmt = self.conn.prepare(
			"SELECT id, title, content, tags, metadata, created_at, updated_at FROM notes ORDER BY updated_at DESC",
		)?;

		let notes: Vec<Note> = stmt.query_map([], Self::row_to_note)?.collect::<Result<Vec<_>, _>>()?;
		Ok(notes)
	}

	/// Updates a note's title, content, tags, and metadata.
	///
	/// The updated_at timestamp is automatically set to the current time.
	/// The FTS index is automatically updated via triggers.
	///
	/// # Example
	///
	/// ```no_run
	/// # use qnote::db::{Database, Note};
	/// # use qnote::config::DatabaseConfig;
	/// # use std::collections::HashMap;
	/// # let db = Database::new(":memory:", &DatabaseConfig::default())?;
	/// # let id = 1;
	/// db.update_note(
	///     id,
	///     "Updated Title",
	///     "Updated content",
	///     &vec!["tag1".to_string()],
	///     &HashMap::new(),
	/// )?;
	/// # Ok::<(), anyhow::Error>(())
	/// ```
	pub fn update_note(
		&self,
		id: i64,
		title: &str,
		content: &str,
		tags: &[String],
		metadata: &HashMap<String, String>,
	) -> Result<()> {
		let tags_json = serde_json::to_string(tags)?;
		let metadata_json = serde_json::to_string(metadata)?;
		self.conn.execute(
			"UPDATE notes SET title = ?1, content = ?2, tags = ?3, metadata = ?4, updated_at = ?5 WHERE id = ?6",
			params![title, content, &tags_json, &metadata_json, &format_rfc3339(&OffsetDateTime::now_utc()), id],
		)?;
		Ok(())
	}

	/// Deletes a note by ID.
	///
	/// The note is automatically removed from the FTS index via triggers.
	///
	/// # Example
	///
	/// ```no_run
	/// # use qnote::db::{Database, Note};
	/// # use qnote::config::DatabaseConfig;
	/// # let db = Database::new(":memory:", &DatabaseConfig::default())?;
	/// db.delete_note(42)?;
	/// println!("Note deleted");
	/// # Ok::<(), anyhow::Error>(())
	/// ```
	pub fn delete_note(&self, id: i64) -> Result<()> {
		self.conn.execute("DELETE FROM notes WHERE id = ?1", params![id])?;
		Ok(())
	}

	/// Searches notes using SQLite FTS5 full-text search.
	///
	/// Uses the FTS5 virtual table for fast, indexed searching across title,
	/// content, tags, and metadata fields. Returns all notes if query is empty.
	///
	/// The search supports FTS5 query syntax including:
	/// - Simple terms: "rust" matches any field containing "rust"
	/// - Phrases: "\"error handling\"" matches the exact phrase
	/// - Boolean: "rust AND async" or "rust OR go"
	/// - Column prefix: "title:meeting" searches only in titles
	///
	/// # Example
	///
	/// ```no_run
	/// # use qnote::db::{Database, Note};
	/// # use qnote::config::DatabaseConfig;
	/// # let db = Database::new(":memory:", &DatabaseConfig::default())?;
	/// let results = db.search_notes("rust")?;
	/// println!("Found {} notes", results.len());
	/// # Ok::<(), anyhow::Error>(())
	/// ```
	pub fn search_notes(&self, query: &str) -> Result<Vec<Note>> {
		if query.is_empty() {
			return self.list_notes();
		}

		let fts_query = if query.contains('"') || query.contains("AND") || query.contains("OR") || query.contains(':') {
			query
		} else {
			&format!("\"{}\" OR {}*", query.replace('"', "\"\""), Self::escape_fts5_token(query))
		};

		let mut stmt = self.conn.prepare(
			"SELECT n.id, n.title, n.content, n.tags, n.metadata, n.created_at, n.updated_at
             FROM notes n
             INNER JOIN notes_fts ON notes_fts.rowid = n.id
             WHERE notes_fts MATCH ?1
             ORDER BY n.updated_at DESC",
		)?;

		let notes: Vec<Note> = stmt.query_map(params![&fts_query], Self::row_to_note)?.collect::<Result<Vec<_>, _>>()?;
		Ok(notes)
	}

	/// Escapes FTS5 special characters for token-based matching.
	fn escape_fts5_token(s: &str) -> String { s.replace('"', "\"\"") }

	/// Creates a backup of the database to the specified path.
	///
	/// Uses SQLite's built-in backup API for safe online backups.
	/// The backup is performed in chunks to avoid blocking other operations.
	///
	/// # Example
	///
	/// ```no_run
	/// # use qnote::db::{Database, Note};
	/// # use qnote::config::DatabaseConfig;
	/// # let db = Database::new(":memory:", &DatabaseConfig::default())?;
	/// db.backup("backup.db")?;
	/// println!("Backup created successfully");
	/// # Ok::<(), anyhow::Error>(())
	/// ```
	pub fn backup(&self, dest_path: &str) -> Result<()> {
		let mut dest = Connection::open(dest_path)?;
		let backup = rusqlite::backup::Backup::new(&self.conn, &mut dest)?;
		backup.run_to_completion(5, std::time::Duration::from_millis(250), None)?;
		Ok(())
	}

	/// Restores the database from a backup file.
	///
	/// **Warning**: This replaces all current data with the backup.
	/// Always prompt for confirmation before calling this method.
	///
	/// # Example
	///
	/// ```no_run
	/// # use qnote::db::{Database, Note};
	/// # use qnote::config::DatabaseConfig;
	/// # let mut db = Database::new(":memory:", &DatabaseConfig::default())?;
	/// db.restore("backup.db")?;
	/// println!("Database restored successfully");
	/// # Ok::<(), anyhow::Error>(())
	/// ```
	pub fn restore(&mut self, source_path: &str) -> Result<()> {
		let source = Connection::open(source_path)?;
		let backup = rusqlite::backup::Backup::new(&source, &mut self.conn)?;
		backup.run_to_completion(5, std::time::Duration::from_millis(250), None)?;
		Ok(())
	}
}
