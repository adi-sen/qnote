---
title: CLI Guide
description: Command-line interface reference
---

Use qnote's CLI for scripting, automation, and quick note operations.

## Creating Notes

```bash
# Basic note
qnote add "Title" "Content"

# With tags
qnote add "Meeting Notes" "Discussed timeline" --tags work,meetings

# With tags and metadata (inline)
qnote add "Sprint Planning" "Planning session @work time:2h status:done"

# With metadata
qnote add "Expense" "Team lunch @expenses amount:850 currency:TRY billable:no"

# From stdin
echo "Quick thought" | qnote add "Thoughts" -
```

### Metadata Support

qnote supports structured metadata using `key:value` format:

```bash
# Time tracking
qnote add "Deep Work" "Analytics work @work time:3h focus:high"

# Status tracking
qnote add "Bug Fix" "Fixed auth @work status:done priority:high commit:abc123"

# Expense tracking
qnote add "Lunch" "Client lunch @expenses amount:450 billable:yes"

# Custom metadata
qnote add "Reading" "Finished chapter @books progress:75% time:45m"
```

**Metadata format:**
- Key must start with lowercase letter: `[a-z][a-z0-9_-]*`
- Value is any non-whitespace text
- Time values support: `2h`, `90m`, `3.5h`, `2h30m`
- Metadata is automatically extracted from content
- URLs like `http://` are NOT parsed as metadata

**View metadata:**
```bash
qnote show "Bug Fix"
# Output includes: Metadata: status:done, priority:high, commit:abc123
```

## Listing Notes

```bash
qnote list                    # All notes
qnote list --tag work         # Filter by tag
qnote list --sort title       # Sort: title, created, updated
qnote list --limit 10         # Limit results
```

## Viewing Notes

```bash
qnote show "meeting"          # Fuzzy match by title
qnote show 1                  # By ID
```

## Editing Notes

```bash
qnote edit "meeting"                        # Open in editor
qnote edit 1 --title "New Title"            # Update title
qnote edit 1 --content "New content"        # Update content
```

## Deleting Notes

```bash
qnote delete "old note"       # With confirmation
qnote delete "old note" --yes # Skip confirmation
```

## Searching

```bash
qnote search "keyword"        # Case-insensitive, partial match
```

## Tags

```bash
qnote tags                    # List all tags with counts
qnote list --tag important    # Filter by tag
```

## Import/Export

```bash
qnote export 1 -o note.md     # Export to file
qnote export 1                # Export to stdout
qnote import note.md          # Import single file
qnote import notes/*.md       # Import multiple
```

**Import format:**
```markdown
Title
@tag1 @tag2
key1:value1 key2:value2

Content...
```

Notes: Metadata on line 3 is optional. Both tags and metadata can also appear inline in content and will be automatically extracted.

## Statistics

```bash
qnote stats                   # Total notes, tags, usage
```

## Configuration

```bash
qnote config --show           # View current config
qnote config                  # Regenerate defaults
```

## Command Reference

### Global Options

```bash
qnote [OPTIONS] <COMMAND>
```

- `-h, --help` - Print help
- `-V, --version` - Print version

### `add`

```bash
qnote add <TITLE> <CONTENT> [OPTIONS]
```

**Options:**
- `-t, --tags <TAGS>` - Comma-separated tags

**Examples:**
```bash
qnote add "Meeting" "Discussed goals"
qnote add "Ideas" "Feature concepts" --tags work,ideas
echo "Quick thought" | qnote add "Thoughts" -
```

### `list`

```bash
qnote list [OPTIONS]
```

**Options:**
- `-t, --tag <TAG>` - Filter by tag
- `-s, --sort <SORT>` - Sort: `title`, `created`, `updated` (default)
- `-l, --limit <LIMIT>` - Max results

**Examples:**
```bash
qnote list
qnote list --tag work --limit 10
```

### `show`

```bash
qnote show <PATTERN>
```

**Examples:**
```bash
qnote show "meeting"
qnote show 1
```

### `edit`

```bash
qnote edit <PATTERN> [OPTIONS]
```

**Options:**
- `--title <TITLE>` - Update title
- `--content <CONTENT>` - Update content

**Examples:**
```bash
qnote edit "meeting"
qnote edit 1 --title "New Title"
```

### `delete`

```bash
qnote delete <PATTERN> [OPTIONS]
```

**Options:**
- `-y, --yes` - Skip confirmation

**Examples:**
```bash
qnote delete "old note"
qnote delete "temp" --yes
```

### `search`

```bash
qnote search <QUERY>
```

**Examples:**
```bash
qnote search "rust"
```

### `tags`

```bash
qnote tags
```

### `import`

```bash
qnote import <FILES>...
```

**Examples:**
```bash
qnote import note.md
qnote import notes/*.md
```

### `export`

```bash
qnote export <PATTERN> [OPTIONS]
```

**Options:**
- `-o, --output <FILE>` - Output file (stdout if omitted)

**Examples:**
```bash
qnote export "meeting" -o notes.md
qnote export 1
```

### `stats`

```bash
qnote stats
```

### `config`

```bash
qnote config [OPTIONS]
```

**Options:**
- `-s, --show` - Display config

**Examples:**
```bash
qnote config           # Regenerate defaults
qnote config --show    # View current
```

### `tui`

```bash
qnote              # Launch TUI (default)
qnote tui          # Explicit
```

## Scripting Examples

**Backup all notes:**
```bash
mkdir -p backup
qnote list | while read -r line; do
  id=$(echo "$line" | awk '{print $1}')
  qnote export "$id" -o "backup/note-$id.md"
done
```

**Quick capture alias:**
```bash
alias qn='qnote add'
alias qf='qnote search'
```

**Clipboard integration:**
```bash
# macOS
qnote add "Clipboard" "$(pbpaste)" --tags clipboard

# Linux (xclip)
qnote add "Clipboard" "$(xclip -o)" --tags clipboard
```

**Capture from file:**
```bash
qnote add "Script" "$(cat script.sh)" --tags code,bash
```

## Tips

- Pattern matching works with fuzzy title search
- Combine with pipes for powerful workflows
- Use `--yes` flag in scripts to avoid confirmations
- Set `EDITOR` environment variable for preferred editor

## Exit Codes

- `0` - Success
- `1` - Error
- `2` - Database error