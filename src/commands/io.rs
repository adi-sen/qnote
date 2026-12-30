use std::{fs, path::{Path, PathBuf}};

use anyhow::{Context, Result};

use crate::{db::{Database, Note}, utils::{note_to_markdown, parse_markdown_file, resolve_note, sanitize_filename}};

// Maximum file size for imports: 10MB
const MAX_IMPORT_FILE_SIZE: u64 = 10 * 1024 * 1024;

fn validate_file_path(path: &Path, is_output: bool) -> Result<PathBuf> {
	let canonical = if path.exists() {
		path.canonicalize().with_context(|| format!("Failed to resolve path: {}", path.display()))?
	} else if is_output {
		if let Some(parent) = path.parent() {
			let file_name = path.file_name().ok_or_else(|| anyhow::anyhow!("Invalid file path: path ends with '..'"))?;
			if parent.as_os_str().is_empty() || parent == Path::new(".") {
				std::env::current_dir()?.join(file_name)
			} else if parent.exists() {
				parent.canonicalize()?.join(file_name)
			} else {
				anyhow::bail!("Parent directory does not exist: {}", parent.display());
			}
		} else {
			std::env::current_dir()?.join(path)
		}
	} else {
		anyhow::bail!("File does not exist: {}", path.display());
	};

	let current_dir = std::env::current_dir()?;
	if !canonical.starts_with(&current_dir) {
		eprintln!("Warning: Path is outside current directory: {}", canonical.display());
	}

	Ok(canonical)
}

fn validate_file_size(path: &Path) -> Result<()> {
	let metadata = fs::metadata(path).with_context(|| format!("Failed to read file metadata: {}", path.display()))?;

	if metadata.len() > MAX_IMPORT_FILE_SIZE {
		anyhow::bail!("File too large: {} bytes (max: {} bytes)", metadata.len(), MAX_IMPORT_FILE_SIZE);
	}

	Ok(())
}

/// Handles the export command - exports a note to markdown file
pub fn handle_export(db: &Database, id_or_title: &str, output: Option<String>) -> Result<()> {
	let id = resolve_note(db, id_or_title)?;
	if let Some(note) = db.get_note(id)? {
		let filename = output.unwrap_or_else(|| format!("{}.md", sanitize_filename(&note.title)));
		let path = Path::new(&filename);

		// Validate output path
		let validated_path = validate_file_path(path, true).context("Failed to validate export path")?;

		let content = note_to_markdown(&note);
		fs::write(&validated_path, content).with_context(|| format!("Failed to write to: {}", validated_path.display()))?;

		println!("Exported to: {}", validated_path.display());
	}
	Ok(())
}

/// Handles the import command - imports notes from markdown files
pub fn handle_import(db: &Database, files: &[String]) -> Result<()> {
	let mut imported = 0;
	for file_path in files {
		let path = Path::new(file_path);
		if !path.exists() {
			eprintln!("Warning: File not found: {file_path}");
			continue;
		}

		// Validate file path and size
		let validated_path = match validate_file_path(path, false) {
			Ok(p) => p,
			Err(e) => {
				eprintln!("Warning: Skipping {file_path}: {e}");
				continue;
			}
		};

		if let Err(e) = validate_file_size(&validated_path) {
			eprintln!("Warning: Skipping {file_path}: {e}");
			continue;
		}

		let content = match fs::read_to_string(&validated_path) {
			Ok(c) => c,
			Err(e) => {
				eprintln!("Warning: Failed to read {file_path}: {e}");
				continue;
			}
		};

		if let Some((title, note_content, tags, metadata)) = parse_markdown_file(&content) {
			let note = Note::with_metadata(title, note_content, tags, metadata);
			db.create_note(&note)?;
			imported += 1;
			println!("Imported: {}", validated_path.display());
		} else {
			eprintln!("Warning: Could not parse: {file_path}");
		}
	}
	println!("\nImported {imported} note(s)");
	Ok(())
}

/// Handles the backup command - creates a database backup
pub fn handle_backup(db: &Database, output: &str) -> Result<()> {
	let path = Path::new(output);
	let validated_path = validate_file_path(path, true).context("Failed to validate backup path")?;

	let path_str = validated_path.to_str().ok_or_else(|| anyhow::anyhow!("Invalid UTF-8 in backup path"))?;
	db.backup(path_str)?;
	println!("Database backed up to: {}", validated_path.display());
	Ok(())
}

/// Handles the restore command - restores database from backup
pub fn handle_restore(db: &mut Database, input: &str, yes: bool) -> Result<()> {
	let path = Path::new(input);
	if !path.exists() {
		anyhow::bail!("Backup file not found: {input}");
	}

	// Validate input path
	let validated_path = validate_file_path(path, false).context("Failed to validate restore path")?;

	if !yes {
		println!("Warning: This will replace all existing notes with the backup.");
		print!("Continue? (y/N): ");
		use std::io::{self, Write};
		io::stdout().flush()?;

		let mut response = String::new();
		io::stdin().read_line(&mut response)?;
		if !response.trim().eq_ignore_ascii_case("y") {
			println!("Restore cancelled.");
			return Ok(());
		}
	}

	let path_str = validated_path.to_str().ok_or_else(|| anyhow::anyhow!("Invalid UTF-8 in restore path"))?;
	db.restore(path_str)?;
	println!("Database restored from: {}", validated_path.display());
	Ok(())
}
