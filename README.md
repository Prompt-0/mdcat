# mdcat

A rich terminal Markdown viewer written in Rust. Like `bat` but for Markdown.

## Features

- 🎨 **Rich ANSI rendering** — headings, bold, italic, strikethrough, blockquotes
- 🔦 **Syntax-highlighted code blocks** — powered by the same engine as `bat` (syntect)
- 🔢 **Line numbers** in code blocks (on by default)
- 📊 **Box-drawn tables** using Unicode box-drawing characters
- 📄 **Smart paging** — auto-pipes through `$PAGER` (less -R) when stdout is a TTY
- 📁 **Multiple files** with styled filename headers
- 📥 **Stdin support** — pipe markdown directly or pass `-` explicitly
- ⚙️ **XDG config** — `~/.config/mdcat/config.toml` with full XDG Base Directory Spec support

## Installation

```bash
git clone https://github.com/you/mdcat
cd mdcat
cargo install --path .
```

## Usage

```bash
# Render a file
mdcat README.md

# Multiple files
mdcat file1.md file2.md

# Read from stdin
echo "# Hello" | mdcat
cat file.md | mdcat

# Explicit stdin sentinel
mdcat intro.md - outro.md

# Options
mdcat --theme Dracula README.md         # choose syntax theme
mdcat --no-line-numbers README.md       # hide line numbers
mdcat --width 80 README.md             # set wrap width
mdcat --plain README.md                # strip all formatting
mdcat --no-pager README.md             # don't page output
mdcat --no-color README.md             # no ANSI colors
mdcat --list-themes                    # list available themes
```

## Configuration

`mdcat` reads `~/.config/mdcat/config.toml` (XDG Base Directory Spec compliant):

```toml
# ~/.config/mdcat/config.toml
theme = "Monokai Extended"
width = 100
line_numbers = true
no_pager = false
no_color = false
```

### XDG Config Precedence

1. `$XDG_CONFIG_HOME/mdcat/config.toml` (default: `~/.config/mdcat/config.toml`)
2. Each directory in `$XDG_CONFIG_DIRS` (colon-separated, default: `/etc/xdg`)
3. Built-in defaults

CLI flags always override config file values.

## License

MIT
