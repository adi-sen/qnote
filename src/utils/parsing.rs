//! Parsing utilities for markdown, tags, and metadata.

use std::{collections::HashMap, iter::Peekable, str::Chars};

/// Type alias for markdown parse result: (title, content, tags, metadata)
type ParseResult = Option<(String, String, Vec<String>, HashMap<String, String>)>;

/// Helper function to consume alphanumeric characters and underscores from a
/// char iterator
fn consume_tag_chars(chars: &mut Peekable<Chars<'_>>) -> String {
	let mut result = String::new();
	while let Some(&c) = chars.peek() {
		if !c.is_alphanumeric() && c != '_' {
			break;
		}
		result.push(c);
		chars.next();
	}
	result
}

/// Helper function to consume non-whitespace characters from a char iterator
fn consume_value_chars(chars: &mut Peekable<Chars<'_>>) -> String {
	let mut result = String::new();
	while let Some(&c) = chars.peek() {
		if c.is_whitespace() {
			break;
		}
		result.push(c);
		chars.next();
	}
	result
}

/// Helper function to consume metadata key characters from a char iterator
fn consume_key_chars(chars: &mut Peekable<Chars<'_>>) -> String {
	let mut result = String::new();
	while let Some(&c) = chars.peek() {
		if !c.is_alphanumeric() && c != '_' && c != '-' {
			break;
		}
		result.push(c);
		chars.next();
	}
	result
}

pub fn extract_tags_and_metadata(text: &str) -> (String, Vec<String>, HashMap<String, String>) {
	let mut result = String::with_capacity(text.len());
	let mut tags = Vec::with_capacity(5);
	let mut metadata = HashMap::with_capacity(5);
	let mut chars = text.chars().peekable();

	while let Some(ch) = chars.next() {
		if ch == '@' {
			if chars.peek().is_some_and(|c| c.is_alphanumeric() || *c == '_') {
				let tag = consume_tag_chars(&mut chars);
				if !tag.is_empty() {
					tags.push(tag);
				}
				continue;
			}
			result.push(ch);
		} else if ch.is_alphabetic() && ch.is_lowercase() {
			let mut key = String::from(ch);
			key.push_str(&consume_key_chars(&mut chars));

			if chars.peek() == Some(&':') {
				chars.next(); // Consume ':'
				let value = consume_value_chars(&mut chars);
				if !value.is_empty() {
					metadata.insert(key, value);
				} else {
					result.push_str(&key);
					result.push(':');
				}
			} else {
				result.push_str(&key);
			}
		} else {
			result.push(ch);
		}
	}

	(result, tags, metadata)
}

/// Parses a markdown file according to qnote's format.
///
/// Expected format:
/// - Line 1: Title (required, but can be empty - will use fallback)
/// - Remaining lines: Note content (body)
/// - Tags can appear anywhere in content using @tag format
/// - Metadata can appear anywhere using key:value format
///
/// Returns None if the note is completely empty.
/// Returns Some((title, content, tags, metadata)) for a valid note.
/// If no explicit title is provided, generates one from the content.
/// Tags and metadata are extracted from entire content and removed from final
/// content.
pub fn parse_markdown_file(content: &str) -> ParseResult {
	let content = content.trim();
	if content.is_empty() {
		return None;
	}

	let mut lines = content.lines();
	let mut title = lines.next()?.trim().to_string();
	// Collect remaining lines - using size_hint for better allocation
	let (lower, _) = lines.size_hint();
	let mut remaining_content = String::with_capacity(lower * 40); // Estimate ~40 chars per line
	for (i, line) in lines.enumerate() {
		if i > 0 {
			remaining_content.push('\n');
		}
		remaining_content.push_str(line);
	}

	// Extract tags and metadata in a single pass
	let (note_content, tags, metadata) = extract_tags_and_metadata(&remaining_content);
	let note_content = note_content.trim().to_string();

	// Title fallback: if no title, generate from content
	if title.is_empty() {
		if note_content.is_empty() {
			return None;
		}
		// Extract first word, stripping markdown headers if present
		title = note_content
			.lines()
			.next()
			.and_then(|first_line| {
				let cleaned = first_line.trim_start_matches('#').trim_start_matches(' ').trim();
				cleaned.split_whitespace().next()
			})
			.unwrap_or("Untitled")
			.to_string();
	}

	Some((title, note_content, tags, metadata))
}

/// Parses a comma-separated string of tags into a vector.
/// Trims whitespace and filters out empty strings.
pub fn parse_tags(tags: Option<String>) -> Vec<String> {
	tags
		.map(|t| {
			t.split(',')
				.filter_map(|s| {
					let trimmed = s.trim();
					(!trimmed.is_empty()).then(|| trimmed.to_string())
				})
				.collect()
		})
		.unwrap_or_default()
}
