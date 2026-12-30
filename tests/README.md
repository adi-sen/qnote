# Integration Tests

This directory contains integration tests for qnote. These tests exercise the public API of the library and verify end-to-end functionality.

## Test Organization

### `db_tests.rs`
Database integration tests covering:
- Note creation, retrieval, update, and deletion
- Full-text search functionality
- Tag-based search
- Metadata support and search
- Backup and restore operations
- Timestamp handling
- Edge cases (empty content, special characters, etc.)

**Note**: Two tests are currently ignored due to an FTS trigger timing issue with the metadata column:
- `test_update_note`
- `test_note_timestamps`

### `parsing_tests.rs`
Parsing utility integration tests covering:
- Tag extraction (`@tag` syntax)
- Metadata extraction (`key:value` syntax)
- Markdown file parsing
- Tag parsing from comma-separated strings
- Edge cases and mixed content

## Running Tests

```sh
# Run all tests (including integration tests)
cargo test

# Run only integration tests
cargo test --test '*'

# Run specific test file
cargo test --test db_tests
cargo test --test parsing_tests

# Run with ignored tests
cargo test -- --ignored
```

## Test Coverage

Current status:
- **25 integration tests** total
- **23 passing**
- **2 ignored** (FTS trigger issue - see TODO)

## TODO

- [ ] Fix FTS trigger timing issue for metadata column updates
- [ ] Re-enable `test_update_note` and `test_note_timestamps`
- [ ] Add CLI command integration tests
- [ ] Add TUI interaction tests (if feasible)