---
title: Advanced Usage
description: Configuration and import/export
---

## Configuration

qnote auto-generates a configuration file on first run. Customize it to fit your workflow.

### Config Location

- **Linux**: `~/.config/qnote/config.toml`
- **macOS**: `~/Library/Application Support/qnote/config.toml`
- **Windows**: `%APPDATA%\qnote\config.toml`

### View and Manage

```bash
qnote config --show    # View current config
qnote config           # Regenerate with defaults
```

### Configuration Options

#### UI Settings

```toml
[ui]
split_ratio = 0.4
message_display_keypresses = 5
preview_scroll_step = 3
preview_max_scroll_buffer = 10
```

- `split_ratio` (0.1-0.9): Note list width as fraction of terminal (0.4 = 40% list, 60% preview)
- `message_display_keypresses`: Keypresses before status messages disappear
- `preview_scroll_step`: Lines to scroll with `Ctrl+j`/`Ctrl+k`
- `preview_max_scroll_buffer`: Maximum lines beyond visible content

#### Editor

```toml
[editor]
default_editor = "nvim"
secure_temp_files = true
```

- `default_editor`: Override `$EDITOR` environment variable
- `secure_temp_files`: Set temp files to 0600 permissions (Unix only)

#### Keybindings

```toml
[keybindings]
quit = "q"
new_note = "n"
delete = "d"
edit = "e"
search = "/"
export = "x"
sort = "s"
goto_top = "g"
goto_bottom = "G"
move_down = "j"
move_up = "k"
```

All keybindings accept single characters. Use uppercase for shifted keys (e.g., `"G"`).

**Note**: `Enter`, `Esc`, `Ctrl+j`, `Ctrl+k` are hardcoded and cannot be changed.

#### Theme

```toml
[theme]
# UI elements
text = "#c0caf5"
unselected_text = "#565f89"
metadata = "#565f89"
hover_indicator = "#7aa2f7"
selection_indicator = "#e0af68"
active_indicator = "#ff9e64"
search_highlight = "#bb9af7"

# Markdown - Headings
h1 = "#7dcfff"
h2 = "#7aa2f7"
h3 = "#7dcfff"
h4_h6 = "#7aa2f7"

# Markdown - Code
code = "#9ece6a"
code_block = "#9ece6a"

# Markdown - Text styles
link = "#7aa2f7"
emphasis = "#ff9e64"
strong = "#c0caf5"
strikethrough = "#565f89"
blockquote = "#565f89"
```

**Color formats:**
- Hex: `"#RRGGBB"` or `"#RGB"` (e.g., `"#7aa2f7"` or `"#7af"`)
- RGB: `"rgb(r, g, b)"` (e.g., `"rgb(122, 162, 247)"`)
- Named: `"red"`, `"blue"`, `"green"`, `"yellow"`, `"cyan"`, `"magenta"`, `"white"`, `"black"`, `"gray"`, etc.
- Indexed: `"0"` to `"255"` for terminal color palette

**Theme elements:**
- `text`: Main text color
- `unselected_text`: Non-selected items in list
- `metadata`: Note IDs and timestamps
- `hover_indicator`: Indicator for hovered items
- `selection_indicator`: Indicator for selected items
- `active_indicator`: Indicator for active/focused items
- `search_highlight`: Search result highlighting
- `h1`, `h2`, `h3`, `h4_h6`: Markdown heading colors
- `code`, `code_block`: Inline code and code block colors
- `link`: Markdown link color
- `emphasis`, `strong`: Italic and bold text colors
- `strikethrough`: Strikethrough text color
- `blockquote`: Blockquote text color

#### Database

```toml
[database]
wal_mode = true
cache_size_kb = -64000
synchronous = "NORMAL"
temp_store = "MEMORY"
```

- `wal_mode`: Enable Write-Ahead Logging (recommended)
- `cache_size_kb`: SQLite cache size (negative = KB, positive = pages)
- `synchronous`: Sync level - `"OFF"`, `"NORMAL"`, `"FULL"`, `"EXTRA"`
- `temp_store`: Temp storage - `"DEFAULT"`, `"FILE"`, `"MEMORY"`

### Example Configs

**Vim-style:**
```toml
[keybindings]
new_note = "a"
edit = "i"
```

**More preview space:**
```toml
[ui]
split_ratio = 0.3  # 30% list, 70% preview
```

**Performance tuned:**
```toml
[database]
cache_size_kb = -128000  # 128MB for large collections
```

**Gruvbox theme:**
```toml
[theme]
text = "#ebdbb2"
unselected_text = "#928374"
metadata = "#928374"
hover_indicator = "#83a598"
selection_indicator = "#fabd2f"
active_indicator = "#fe8019"
search_highlight = "#d3869b"
h1 = "#8ec07c"
h2 = "#83a598"
h3 = "#8ec07c"
h4_h6 = "#83a598"
code = "#b8bb26"
code_block = "#b8bb26"
link = "#83a598"
emphasis = "#fe8019"
strong = "#ebdbb2"
strikethrough = "#928374"
blockquote = "#928374"
```

**Catppuccin Mocha theme:**
```toml
[theme]
text = "#cdd6f4"
unselected_text = "#6c7086"
metadata = "#6c7086"
hover_indicator = "#89b4fa"
selection_indicator = "#f9e2af"
active_indicator = "#fab387"
search_highlight = "#cba6f7"
h1 = "#89dceb"
h2 = "#89b4fa"
h3 = "#89dceb"
h4_h6 = "#89b4fa"
code = "#a6e3a1"
code_block = "#a6e3a1"
link = "#89b4fa"
emphasis = "#fab387"
strong = "#cdd6f4"
strikethrough = "#6c7086"
blockquote = "#6c7086"
```

### Tips

- Config is auto-generated on first run
- Edit directly with your text editor
- Restart qnote to apply changes
- Use `--wait` flag for GUI editors: `"code --wait"`
- Increase cache size for large note collections (>1000 notes)

### Troubleshooting

**Config not loading**: Check TOML syntax with `qnote config --show` or regenerate with `qnote config`

**Editor not opening**: Set `$EDITOR` or use `default_editor` in config

**Performance issues**: Increase `cache_size_kb`, ensure `wal_mode = true`

## Import & Export

Import notes from markdown files and export them for use in other applications.

### Exporting Notes

```bash
qnote export "meeting" -o notes.md   # Export to file
qnote export "meeting"               # Export to stdout
```

#### Export Format

```markdown
Note Title
@tag1 @tag2
key1:value1 key2:value2

Note content goes here.
Markdown formatting is preserved.
```

Exported notes include all metadata. The format preserves:
- Title (line 1)
- Tags with `@` prefix (line 2)
- Metadata as `key:value` pairs (line 3)
- Content (line 4+)

#### Batch Export

**Export by tag:**
```bash
qnote list --tag work | while read -r line; do
  id=$(echo "$line" | awk '{print $1}')
  qnote export "$id" -o "export/note-$id.md"
done
```

**Export all notes:**
```bash
mkdir -p backup
qnote list | while read -r line; do
  id=$(echo "$line" | awk '{print $1}')
  qnote export "$id" -o "backup/note-$id.md"
done
```

### Importing Notes

```bash
qnote import note.md        # Single file
qnote import notes/*.md     # Multiple files
```

#### Import Format

```markdown
Title on first line
@tag1 @tag2
key1:value1 key2:value2

Content starts on line 5.
Inline tags like @tag3 and inline metadata time:2h also work.
```

**Format rules:**
- **Line 1**: Title (required)
- **Line 2**: Tags (optional, space-separated with `@` prefix)
- **Line 3**: Metadata (optional, space-separated `key:value` pairs)
- **Line 4**: Blank line
- **Line 5+**: Content (tags and metadata can also appear inline and will be extracted)

**Metadata rules:**
- Format: `key:value` where key starts with lowercase letter `[a-z][a-z0-9_-]*`
- Values: any non-whitespace text
- Time values: `2h`, `90m`, `3.5h`, `2h30m` (auto-converted to decimal hours)
- Inline extraction: metadata anywhere in content is automatically extracted

#### Examples

**Simple note:**
```markdown
Quick Thought

Just a note without tags.
```

**With tags:**
```markdown
Meeting Notes
@work @meetings

Discussed project timeline.
```

**With tags and metadata:**
```markdown
Sprint Planning
@work @meetings
time:2h participants:8 status:done

Discussed sprint goals and assigned tasks.
Action items documented in separate tickets.
```

**With inline extraction:**
```markdown
Bug Fix
@work

Fixed authentication issue time:3h status:done commit:abc123 priority:high
The bug was caused by expired cache entries.
```

### Use Cases

#### Backup and Restore

**Create backup:**
```bash
mkdir -p ~/qnote-backup
qnote list | while read -r line; do
  id=$(echo "$line" | awk '{print $1}')
  qnote export "$id" -o "~/qnote-backup/note-$id.md"
done
```

**Restore:**
```bash
qnote import ~/qnote-backup/*.md
```

#### Migrate from Other Tools

Most note apps export to markdown. After exporting:

1. Ensure proper format (title, tags, blank line, content)
2. Reformat if needed with a script
3. Import: `qnote import *.md`

#### Share Notes

```bash
qnote export "ideas" -o ideas.md
# Share via email, git, etc.
```

#### Database Backup

For complete backups including metadata:

```bash
# Backup
cp ~/.local/share/qnote/notes.db ~/backup/notes.db.backup

# Restore
cp ~/backup/notes.db.backup ~/.local/share/qnote/notes.db
```

### Tips

- Test imports with a few files first
- Backup database for complete preservation of metadata
- Use consistent format for batch imports
- Script common import/export workflows

## Database Location

- **Linux**: `~/.local/share/qnote/notes.db`
- **macOS**: `~/Library/Application Support/qnote/notes.db`
- **Windows**: `%APPDATA%\qnote\notes.db`
