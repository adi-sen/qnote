---
title: Getting Started
description: Install and start using qnote
---

## Installation

### From Crates.io (Recommended)

```bash
cargo install qnote
```

### Pre-built Binaries

**Linux/macOS:**
```bash
curl -sSL https://raw.githubusercontent.com/adi-sen/qnote/master/scripts/install.sh | bash
```

Or download manually from [Releases](https://github.com/adi-sen/qnote/releases) and move to `~/.local/bin/`.

**Windows:**

Download `qnote-Windows-x86_64.exe` from [Releases](https://github.com/adi-sen/qnote/releases), rename to `qnote.exe`, and add to PATH.

### From Source

```bash
git clone https://github.com/adi-sen/qnote.git
cd qnote
cargo install --path .
```

**Build variants:**

- Default: `cargo install --path .` (links system SQLite, smaller binary)
- Bundled: `cargo install --path . --features bundled` (portable, no dependencies)

### Verify Installation

```bash
qnote --version
```

### Troubleshooting

**Command not found:** Add install directory to PATH
```bash
# For cargo installs
export PATH="$HOME/.cargo/bin:$PATH"

# For manual installs
export PATH="$HOME/.local/bin:$PATH"
```

**SQLite errors:** Install development libraries or use bundled build
- Ubuntu/Debian: `sudo apt install libsqlite3-dev`
- Fedora/RHEL: `sudo dnf install sqlite-devel`
- macOS: `brew install sqlite`

## Quick Start

### Launch TUI

```bash
qnote
```

Opens the interactive terminal UI for browsing, creating, and searching notes.

### Create Your First Note

**In TUI:** Press `n`, write in your editor:
```markdown
My First Note
@getting-started @tutorial

This is the content. Supports **markdown**!
```

**In CLI:**
```bash
qnote add "My First Note" "This is the content" --tags getting-started,tutorial
```

### Browse and Search

**TUI:**
- `j`/`k` or arrows to navigate
- `/` to search (fuzzy matching)
- `Ctrl+j`/`Ctrl+k` to scroll preview

**CLI:**
```bash
qnote list                    # All notes
qnote list --tag tutorial     # Filter by tag
qnote search "markdown"       # Search content
qnote show "first"            # Show specific note
```

### Edit Notes

**TUI:** Select with `j`/`k`, press `e`

**CLI:**
```bash
qnote edit "first"                      # Open in editor
qnote edit "first" --title "New Title"  # Update directly
```

### Tags

Add tags on line 2 when editing:
```markdown
Note Title
@work @important @project-x

Content here...
```

```bash
qnote tags              # List all tags
qnote list --tag work   # Filter by tag
```

### Import/Export

```bash
qnote export "first" -o note.md   # Export
qnote import note.md              # Import
```

### Essential Keybindings

| Key | Action |
|-----|--------|
| `n` | New note |
| `e` | Edit note |
| `d` | Delete note |
| `/` | Search |
| `s` | Cycle sort |
| `x` | Export |
| `j`/`k` | Navigate |
| `g`/`G` | Top/bottom |
| `q` | Quit |

### Configuration

```bash
qnote config --show   # View config
qnote config          # Regenerate with defaults
```

Config location:
- Linux: `~/.config/qnote/config.toml`
- macOS: `~/Library/Application Support/qnote/config.toml`
- Windows: `%APPDATA%\qnote\config.toml`

### Quick Tips

Shell aliases for rapid capture:
```bash
alias qn='qnote add'
alias qf='qnote search'
```

Combine with other tools:
```bash
qnote add "Clipboard" "$(pbpaste)" --tags quick
```

## Next Steps

- [CLI Guide](/qnote/cli/) - Command reference
- [TUI Guide](/qnote/tui/) - Master the interface
- [Advanced](/qnote/advanced/) - Configuration & import/export