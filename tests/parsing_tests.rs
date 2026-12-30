use qnote::utils::{extract_tags_and_metadata, parse_markdown_file, parse_tags};

#[test]
fn test_extract_tags() {
	let (text, tags, _metadata) = extract_tags_and_metadata("Hello @world and @rust programming");
	assert_eq!(text, "Hello  and  programming");
	assert_eq!(tags, vec!["world", "rust"]);
}

#[test]
fn test_extract_tags_no_tags() {
	let (text, tags, _metadata) = extract_tags_and_metadata("Hello world");
	assert_eq!(text, "Hello world");
	assert!(tags.is_empty());
}

#[test]
fn test_extract_tags_multiple() {
	let (text, tags, _metadata) = extract_tags_and_metadata("@urgent @work @bug fix needed");
	assert_eq!(text, "   fix needed");
	assert_eq!(tags, vec!["urgent", "work", "bug"]);
}

#[test]
fn test_extract_metadata() {
	let (text, _tags, metadata) = extract_tags_and_metadata("Fixed bug time:2h status:done priority:high");
	assert_eq!(text, "Fixed bug   ");
	assert_eq!(metadata.get("time"), Some(&"2h".to_string()));
	assert_eq!(metadata.get("status"), Some(&"done".to_string()));
	assert_eq!(metadata.get("priority"), Some(&"high".to_string()));
}

#[test]
fn test_extract_metadata_no_metadata() {
	let (text, _tags, metadata) = extract_tags_and_metadata("Just plain text");
	assert_eq!(text, "Just plain text");
	assert!(metadata.is_empty());
}

#[test]
fn test_extract_metadata_mixed() {
	let (text, _tags, metadata) = extract_tags_and_metadata("Review code status:pending time:1h and deploy");
	assert_eq!(text, "Review code   and deploy");
	assert_eq!(metadata.get("status"), Some(&"pending".to_string()));
	assert_eq!(metadata.get("time"), Some(&"1h".to_string()));
}

#[test]
fn test_combined_tags_and_metadata() {
	let (text, tags, metadata) = extract_tags_and_metadata("Fix @bug time:2h status:done @urgent");
	assert_eq!(text, "Fix    ");
	assert_eq!(tags, vec!["bug", "urgent"]);
	assert_eq!(metadata.get("time"), Some(&"2h".to_string()));
	assert_eq!(metadata.get("status"), Some(&"done".to_string()));
}

#[test]
fn test_parse_markdown_file() {
	let content = "My Note\nThis is content @work time:1h status:done";
	let result = parse_markdown_file(content);
	assert!(result.is_some());
	let (title, _content, tags, metadata) = result.unwrap();
	assert_eq!(title, "My Note");
	assert_eq!(tags, vec!["work"]);
	assert_eq!(metadata.get("time"), Some(&"1h".to_string()));
	assert_eq!(metadata.get("status"), Some(&"done".to_string()));
}

#[test]
fn test_parse_markdown_file_with_heading() {
	let content = "# Project Notes\nSome content here @project";
	let result = parse_markdown_file(content);
	assert!(result.is_some());
	let (title, _content, tags, _metadata) = result.unwrap();
	assert_eq!(title, "# Project Notes");
	assert_eq!(tags, vec!["project"]);
}

#[test]
fn test_parse_markdown_file_empty() {
	let content = "";
	let result = parse_markdown_file(content);
	assert!(result.is_none());
}

#[test]
fn test_parse_tags() {
	let tags = parse_tags(Some("work, ideas, rust".to_string()));
	assert_eq!(tags, vec!["work", "ideas", "rust"]);
}

#[test]
fn test_parse_tags_with_spaces() {
	let tags = parse_tags(Some(" work , ideas , rust ".to_string()));
	assert_eq!(tags, vec!["work", "ideas", "rust"]);
}

#[test]
fn test_parse_tags_none() {
	let tags = parse_tags(None);
	assert!(tags.is_empty());
}

#[test]
fn test_parse_tags_empty_string() {
	let tags = parse_tags(Some("".to_string()));
	assert!(tags.is_empty());
}
