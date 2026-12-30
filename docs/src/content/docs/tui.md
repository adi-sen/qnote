---
title: TUI Guide
description: Terminal user interface reference
---

Launch the interactive TUI with `qnote`. The interface shows a note list on the left and markdown preview on the right.

## Interface Layout

**Left Pane**: Note list with titles, IDs, and tags
**Right Pane**: Markdown preview with syntax highlighting

## Navigation

| Key | Action |
|-----|--------|
| `j` / `k` / `↓` / `↑` | Move selection |
| `g` / `G` | Jump to top/bottom |
| `Ctrl+j` / `Ctrl+k` | Scroll preview |

## Actions

| Key | Action |
|-----|--------|
| `n` | Create note (opens editor) |
| `e` / `Enter` | Edit note |
| `d` | Delete note |
| `x` | Export to markdown |
| `s` | Cycle sort mode |
| `q` | Quit |

## Search

Press `/` to enter search mode:

- **Fuzzy matching**: Finds notes even with typos
- **Searches**: Titles and content
- **Tag filtering**: Type tag name (e.g., `work` or `@work`)
- `Ctrl+n` / `Ctrl+p`: Navigate matches
- `Enter`: Select note and exit search
- `Esc`: Clear search

## Sorting

Press `s` to cycle through:
1. **Updated** (default) - Most recent first
2. **Created** - Newest first
3. **Title** - Alphabetical

## Note Format

When creating/editing, use this format:

```markdown
Note Title
@tag1 @tag2

Content starts here...
```

- **Line 1**: Title
- **Line 2**: Tags (space-separated with `@` prefix)
- **Line 3**: Blank
- **Line 4+**: Content

## Workflow Tips

**Quick find and edit:**
1. Press `/`
2. Type search term
3. Press `Enter` to select
4. Press `e` to edit

**Tag filtering:**
- Press `/` and type tag name
- Works with or without `@` prefix

**Bulk tagging:**
- Edit note with `e`
- Add multiple tags: `@work @urgent @project-x`

## Complete Keybindings

| Category | Key | Action |
|----------|-----|--------|
| **Navigation** | `j` / `k` | Move up/down |
| | `g` / `G` | Top/bottom |
| | `Ctrl+j` / `Ctrl+k` | Scroll preview |
| **Actions** | `n` | New note |
| | `e` / `Enter` | Edit |
| | `d` | Delete |
| | `x` | Export |
| **Search** | `/` | Search mode |
| | `Ctrl+n` / `Ctrl+p` | Next/prev match |
| | `Enter` | Select |
| | `Esc` | Clear |
| **Other** | `s` | Sort mode |
| | `q` | Quit |

## Customization

Edit `config.toml` to customize keybindings:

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

**Hardcoded keys** (cannot be changed):
- `Enter` - Edit note
- `Esc` - Clear/cancel
- `↑` / `↓` - Navigate
- `Ctrl+j` / `Ctrl+k` - Scroll preview
- `Ctrl+n` / `Ctrl+p` - Search navigation

### Preset Configs

**Vim-style:**
```toml
[keybindings]
new_note = "a"
edit = "i"
```

**Emacs-style:**
```toml
[keybindings]
search = "s"
sort = "o"
goto_top = "a"
goto_bottom = "e"
move_down = "n"
move_up = "p"
```

## Quick Reference

```
Navigation    j/k, ↓/↑   Move      g/G    Top/Bottom
Actions       n          New       e      Edit
              d          Delete    x      Export
Search        /          Search    Esc    Clear
              Ctrl+n/p   Navigate
Other         s          Sort      q      Quit
```
