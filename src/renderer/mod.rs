//! Markdown renderer: walks pulldown-cmark events and produces styled ANSI output.

pub mod style;
pub mod codeblock;
pub mod table;

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd, Alignment};
use textwrap::wrap;
use crate::config::ResolvedConfig;
use self::style::*;

/// Render a markdown string to an ANSI-styled string.
pub fn render(markdown: &str, cfg: &ResolvedConfig) -> String {
    if cfg.plain {
        return render_plain(markdown);
    }

    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    opts.insert(Options::ENABLE_SMART_PUNCTUATION);

    let parser = Parser::new_ext(markdown, opts);

    let mut ctx = RenderContext::new(cfg.clone());
    ctx.render_events(parser);
    ctx.finish()
}

/// Strip all markdown formatting and return plain text.
fn render_plain(markdown: &str) -> String {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);

    let parser = Parser::new_ext(markdown, opts);
    let mut out = String::new();
    for event in parser {
        match event {
            Event::Text(t) | Event::Code(t) => out.push_str(&t),
            Event::SoftBreak | Event::HardBreak => out.push('\n'),
            Event::End(TagEnd::Paragraph) => out.push_str("\n\n"),
            Event::End(TagEnd::Heading(_)) => out.push('\n'),
            _ => {}
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Render context
// ---------------------------------------------------------------------------

struct RenderContext {
    cfg: ResolvedConfig,
    output: String,

    // Inline buffer: accumulates text inside a tag before flushing
    inline_buf: String,

    // Style stack for inline nesting (e.g. bold inside italic)
    style_stack: Vec<&'static str>,

    // Heading level currently open (1-6)
    heading_level: Option<u8>,

    // List state
    list_depth: usize,          // nesting depth (0 = not in list)
    list_ordered: Vec<bool>,    // whether each depth is ordered
    list_counters: Vec<usize>,  // current item number per ordered depth
    in_item: bool,              // currently rendering a list item
    item_content: String,       // accumulated item text (first line)
    item_extra: String,         // accumulated sub-lists/extra output within item

    // Blockquote depth
    bq_depth: usize,

    // Link accumulation
    in_link: bool,
    link_url: String,

    // Table accumulation
    in_table: bool,
    table_rows: Vec<Vec<String>>,
    current_row: Vec<String>,
    current_cell: String,
    table_alignments: Vec<Alignment>,

    // Code block state
    code_lang: Option<String>,
}

impl RenderContext {
    fn new(cfg: ResolvedConfig) -> Self {
        Self {
            cfg,
            output: String::new(),
            inline_buf: String::new(),
            style_stack: Vec::new(),
            heading_level: None,
            list_depth: 0,
            list_ordered: Vec::new(),
            list_counters: Vec::new(),
            in_item: false,
            item_content: String::new(),
            item_extra: String::new(),
            bq_depth: 0,
            in_link: false,
            link_url: String::new(),
            in_table: false,
            table_rows: Vec::new(),
            current_row: Vec::new(),
            current_cell: String::new(),
            table_alignments: Vec::new(),
            code_lang: None,
        }
    }

    fn finish(mut self) -> String {
        if !self.inline_buf.is_empty() {
            self.output.push_str(&self.inline_buf);
        }
        self.output
    }

    fn push_style(&mut self, s: &'static str) {
        self.style_stack.push(s);
        self.inline_buf.push_str(s);
    }

    fn pop_style(&mut self) {
        self.style_stack.pop();
        // Reset and re-apply remaining styles
        self.inline_buf.push_str(RESET);
        for &s in &self.style_stack {
            self.inline_buf.push_str(s);
        }
    }

    fn current_indent(&self) -> String {
        if self.list_depth > 0 {
            "  ".repeat(self.list_depth - 1)
        } else {
            String::new()
        }
    }

    fn flush_inline_buf(&mut self) {
        if !self.inline_buf.is_empty() {
            let text = std::mem::take(&mut self.inline_buf);
            if self.in_item {
                // Inside a list item: accumulate into item_content
                self.item_content.push_str(&text);
            } else if self.bq_depth > 0 && !self.in_table {
                let prefix = format!(
                    "{}{}{} ",
                    BLOCKQUOTE,
                    "▎ ".repeat(self.bq_depth),
                    RESET
                );
                let prefixed = text
                    .lines()
                    .map(|l| format!("{}{}", prefix, l))
                    .collect::<Vec<_>>()
                    .join("\n");
                self.output.push_str(&prefixed);
                self.output.push('\n');
            } else {
                self.output.push_str(&text);
            }
        }
    }

    fn render_events<'a>(&mut self, parser: impl Iterator<Item = Event<'a>>) {
        for event in parser {
            match event {
                // ── Text ──────────────────────────────────────────────────
                Event::Text(text) => {
                    if self.in_table {
                        self.current_cell.push_str(&text);
                    } else {
                        self.inline_buf.push_str(&text);
                    }
                }

                Event::SoftBreak => {
                    if !self.in_table {
                        self.inline_buf.push(' ');
                    }
                }

                Event::HardBreak => {
                    if !self.in_table {
                        self.inline_buf.push('\n');
                    }
                }

                Event::Code(code) => {
                    let rendered = if self.cfg.no_color {
                        format!("`{}`", code)
                    } else {
                        format!("{}{}`{}`{}", INLINE_CODE, RESET, code, RESET)
                    };
                    if self.in_table {
                        self.current_cell.push_str(&rendered);
                    } else {
                        self.inline_buf.push_str(&rendered);
                    }
                }

                // ── Tags: Start ───────────────────────────────────────────
                Event::Start(tag) => self.handle_start(tag),

                // ── Tags: End ─────────────────────────────────────────────
                Event::End(tag) => self.handle_end(tag),

                // ── Code block ───────────────────────────────────────────
                Event::InlineHtml(_) | Event::Html(_) => {}

                Event::Rule => {
                    self.flush_inline_buf();
                    let rule = format!(
                        "{}{}{}\n\n",
                        BORDER,
                        "─".repeat(self.cfg.width),
                        RESET
                    );
                    self.output.push_str(&rule);
                }

                Event::TaskListMarker(checked) => {
                    let marker = if checked {
                        format!("{}✓{} ", TASK_DONE, RESET)
                    } else {
                        format!("{}✗{} ", TASK_TODO, RESET)
                    };
                    self.inline_buf.push_str(&marker);
                }

                Event::FootnoteReference(_) => {}
                Event::InlineMath(_) | Event::DisplayMath(_) => {}
            }
        }
    }

    fn handle_start(&mut self, tag: Tag) {
        match tag {
            Tag::Heading { level, .. } => {
                self.flush_inline_buf();
                self.output.push('\n');
                let lvl = heading_level_to_u8(level);
                self.heading_level = Some(lvl);
                if !self.cfg.no_color {
                    self.inline_buf.push_str(heading_style(lvl));
                }
            }

            Tag::Paragraph => {}

            Tag::Emphasis => {
                if !self.cfg.no_color {
                    self.push_style(ITALIC);
                }
            }

            Tag::Strong => {
                if !self.cfg.no_color {
                    self.push_style(BOLD);
                }
            }

            Tag::Strikethrough => {
                if !self.cfg.no_color {
                    self.push_style(STRIKETHROUGH);
                }
            }

            Tag::Link { dest_url, .. } => {
                self.in_link = true;
                self.link_url = dest_url.to_string();
                if !self.cfg.no_color {
                    self.push_style(LINK_TEXT);
                }
            }

            Tag::Image { dest_url, title, .. } => {
                // Render as [image: title] (url)
                let t = if title.is_empty() { dest_url.to_string() } else { title.to_string() };
                let rendered = if self.cfg.no_color {
                    format!("[image: {}]", t)
                } else {
                    format!(
                        "{}[image: {}]{} {}({}){} ",
                        LINK_TEXT, t, RESET, LINK_URL, dest_url, RESET
                    )
                };
                self.inline_buf.push_str(&rendered);
            }

            Tag::BlockQuote(_) => {
                self.flush_inline_buf();
                self.bq_depth += 1;
            }

            Tag::CodeBlock(kind) => {
                self.flush_inline_buf();
                use pulldown_cmark::CodeBlockKind;
                self.code_lang = match kind {
                    CodeBlockKind::Fenced(lang) if !lang.is_empty() => Some(lang.to_string()),
                    _ => None,
                };
            }

            Tag::List(start) => {
                self.flush_inline_buf();
                // If we're inside an item and a sublist starts, flush item_content
                // so we can emit the bullet before the sublist lines
                if self.in_item && !self.item_content.is_empty() {
                    let bullet = self.make_bullet(&self.item_content.trim().to_string());
                    self.item_extra.push_str(&bullet);
                    self.item_extra.push('\n');
                    self.item_content.clear();
                }
                self.list_depth += 1;
                self.list_ordered.push(start.is_some());
                self.list_counters.push(start.unwrap_or(1) as usize);
            }

            Tag::Item => {
                self.flush_inline_buf();
                self.in_item = true;
                self.item_content.clear();
            }

            Tag::Table(alignments) => {
                self.flush_inline_buf();
                self.in_table = true;
                self.table_rows.clear();
                self.table_alignments = alignments;
            }

            Tag::TableHead => {
                self.current_row.clear();
            }

            Tag::TableRow => {
                self.current_row.clear();
            }

            Tag::TableCell => {
                self.current_cell.clear();
            }

            Tag::HtmlBlock => {}
            Tag::FootnoteDefinition(_) => {}
            Tag::DefinitionList
            | Tag::DefinitionListTitle
            | Tag::DefinitionListDefinition => {}
            Tag::MetadataBlock(_) => {}
        }
    }

    fn handle_end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Heading(level) => {
                let lvl = heading_level_to_u8(level);
                let text = std::mem::take(&mut self.inline_buf);
                let text = text.trim_end().to_string();

                // Strip the leading style code from the buffer text
                // (it was pushed in handle_start before buffer text)
                let clean_text = strip_ansi(&text);
                let border_char = heading_border_char(lvl);
                let border_len = if lvl == 1 { self.cfg.width } else { clean_text.chars().count() };
                let border = border_char.repeat(border_len);

                if self.cfg.no_color {
                    let prefix = "#".repeat(lvl as usize);
                    self.output.push_str(&format!("{} {}\n\n", prefix, clean_text));
                } else {
                    self.output.push_str(&format!(
                        "{}{}\n{}{}{}\n\n",
                        text, RESET,
                        BORDER, border, RESET
                    ));
                }
                self.heading_level = None;
                self.style_stack.clear();
            }

            TagEnd::Paragraph => {
                // Wrap text to configured width
                let raw = std::mem::take(&mut self.inline_buf);
                if !raw.trim().is_empty() {
                    let indent = self.current_indent();
                    let wrap_width = self.cfg.width.saturating_sub(indent.len());
                    let clean = strip_ansi(&raw);
                    // Re-render with wrapping, preserving original styled text
                    // Simple approach: wrap the clean text but output the styled version
                    // For correctness we output styled + newline (wrapping ANSI is complex)
                    let lines = wrap(&clean, wrap_width);

                    if self.bq_depth > 0 {
                        let prefix = format!(
                            "{}{}{} ",
                            BLOCKQUOTE,
                            "▎ ".repeat(self.bq_depth),
                            RESET
                        );
                        // Re-apply styling from original but use wrapped clean lines
                        for line in &lines {
                            self.output.push_str(&format!("{}{}\n", prefix, line));
                        }
                    } else {
                        // Output the original styled text (single paragraph, may be long)
                        // with a trailing double newline
                        self.output.push_str(&raw);
                        self.output.push('\n');
                    }
                    self.output.push('\n');
                }
                self.style_stack.clear();
            }

            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough => {
                if !self.cfg.no_color {
                    self.pop_style();
                }
            }

            TagEnd::Link => {
                if !self.cfg.no_color {
                    self.pop_style();
                }
                if !self.link_url.is_empty() {
                    let url_suffix = format!(
                        " {}({}){} ",
                        LINK_URL, self.link_url, RESET
                    );
                    if self.cfg.no_color {
                        self.inline_buf.push_str(&format!(" ({})", self.link_url));
                    } else {
                        self.inline_buf.push_str(&url_suffix);
                    }
                }
                self.in_link = false;
                self.link_url.clear();
            }

            TagEnd::Image => {}

            TagEnd::BlockQuote(_) => {
                self.flush_inline_buf();
                if self.bq_depth > 0 {
                    self.bq_depth -= 1;
                }
                self.output.push('\n');
            }

            TagEnd::CodeBlock => {
                let code = std::mem::take(&mut self.inline_buf);
                let lang = self.code_lang.take();
                let rendered = codeblock::render(
                    code.trim_end_matches('\n'),
                    lang.as_deref(),
                    &self.cfg.theme,
                    self.cfg.line_numbers,
                    self.cfg.width,
                    self.cfg.no_color,
                );
                self.output.push_str(&rendered);
                self.output.push('\n');
            }

            TagEnd::List(_) => {
                self.flush_inline_buf();
                // If we're in an item and this list ends, capture its output into item_extra
                self.list_depth -= 1;
                self.list_ordered.pop();
                self.list_counters.pop();
                if self.list_depth == 0 {
                    // Top-level list ended; flush item_extra if any
                    let extra = std::mem::take(&mut self.item_extra);
                    if !extra.is_empty() {
                        self.output.push_str(&extra);
                    }
                    self.output.push('\n');
                }
            }

            TagEnd::Item => {
                self.flush_inline_buf();
                let text = std::mem::take(&mut self.item_content);
                let text = text.trim().to_string();

                if !text.is_empty() {
                    let bullet = self.make_bullet(&text);
                    if self.list_depth > 1 {
                        // Nested: accumulate into item_extra of parent
                        self.item_extra.push_str(&bullet);
                        self.item_extra.push('\n');
                    } else {
                        self.output.push_str(&bullet);
                        self.output.push('\n');
                        // Flush any sub-list output
                        let extra = std::mem::take(&mut self.item_extra);
                        self.output.push_str(&extra);
                    }
                } else {
                    // Item was only sub-lists
                    if self.list_depth <= 1 {
                        let extra = std::mem::take(&mut self.item_extra);
                        self.output.push_str(&extra);
                    }
                }
                self.in_item = false;
                self.style_stack.clear();
            }

            TagEnd::Table => {
                self.in_table = false;
                let rows = std::mem::take(&mut self.table_rows);
                let rendered = table::render(&rows);
                self.output.push_str(&rendered);
            }

            TagEnd::TableHead => {
                let row = std::mem::take(&mut self.current_row);
                self.table_rows.push(row);
            }

            TagEnd::TableRow => {
                let row = std::mem::take(&mut self.current_row);
                self.table_rows.push(row);
            }

            TagEnd::TableCell => {
                let cell = std::mem::take(&mut self.current_cell);
                self.current_row.push(cell);
            }

            TagEnd::HtmlBlock => {}
            TagEnd::FootnoteDefinition => {}
            TagEnd::DefinitionList
            | TagEnd::DefinitionListTitle
            | TagEnd::DefinitionListDefinition => {}
            TagEnd::MetadataBlock(_) => {}
        }
    }

    /// Format a list item's text with the appropriate bullet/number prefix.
    fn make_bullet(&mut self, text: &str) -> String {
        let depth = self.list_depth.saturating_sub(1);
        let indent = "  ".repeat(depth);
        let ordered = self.list_ordered.last().copied().unwrap_or(false);

        if ordered {
            let n = self.list_counters.last_mut().unwrap();
            let s = format!(
                "{}{}{}{}. {}",
                indent,
                BULLET_COLORS[depth % 3],
                n,
                RESET,
                text
            );
            *n += 1;
            s
        } else {
            let b = BULLETS[depth % 3];
            format!(
                "{}{}{}{} {}",
                indent,
                BULLET_COLORS[depth % 3],
                b,
                RESET,
                text
            )
        }
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn heading_level_to_u8(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

/// Strip ANSI escape sequences from a string.
pub fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_esc = false;
    for ch in s.chars() {
        if ch == '\x1b' {
            in_esc = true;
        } else if in_esc {
            if ch == 'm' {
                in_esc = false;
            }
        } else {
            out.push(ch);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ResolvedConfig;

    fn default_cfg() -> ResolvedConfig {
        ResolvedConfig {
            theme: "Monokai Extended".into(),
            width: 80,
            line_numbers: true,
            no_pager: true,
            no_color: false,
            plain: false,
        }
    }

    #[test]
    fn test_h1_has_double_border() {
        let cfg = default_cfg();
        let out = render("# Hello World\n", &cfg);
        assert!(out.contains("═"), "H1 should have ═ border");
        assert!(out.contains("Hello World"));
    }

    #[test]
    fn test_h2_has_single_border() {
        let cfg = default_cfg();
        let out = render("## Section\n", &cfg);
        assert!(out.contains("─"), "H2 should have ─ border");
    }

    #[test]
    fn test_bold_contains_ansi() {
        let cfg = default_cfg();
        let out = render("**bold text**\n", &cfg);
        assert!(out.contains("bold text"));
        assert!(out.contains("\x1b[1m"), "bold should have ANSI bold code");
    }

    #[test]
    fn test_italic_contains_ansi() {
        let cfg = default_cfg();
        let out = render("_italic text_\n", &cfg);
        assert!(out.contains("italic text"));
        assert!(out.contains("\x1b[3m"), "italic should have ANSI italic code");
    }

    #[test]
    fn test_strikethrough() {
        let cfg = default_cfg();
        let out = render("~~struck~~\n", &cfg);
        assert!(out.contains("struck"));
        assert!(out.contains("\x1b[9m"));
    }

    #[test]
    fn test_blockquote_has_prefix() {
        let cfg = default_cfg();
        let out = render("> A blockquote\n", &cfg);
        assert!(out.contains("▎"), "blockquote should have ▎ prefix");
        assert!(out.contains("A blockquote"));
    }

    #[test]
    fn test_unordered_list_bullets() {
        let cfg = default_cfg();
        let out = render("- item one\n- item two\n", &cfg);
        assert!(out.contains("•") || out.contains("◦") || out.contains("▸"));
        assert!(out.contains("item one"));
        assert!(out.contains("item two"));
    }

    #[test]
    fn test_task_list_checked() {
        let cfg = default_cfg();
        let out = render("- [x] done\n- [ ] todo\n", &cfg);
        assert!(out.contains("✓"));
        assert!(out.contains("✗"));
    }

    #[test]
    fn test_plain_mode_no_ansi() {
        let mut cfg = default_cfg();
        cfg.plain = true;
        let out = render("# Title\n**bold**\n", &cfg);
        assert!(!out.contains("\x1b["), "plain mode should have no ANSI codes");
        assert!(out.contains("Title"));
        assert!(out.contains("bold"));
    }

    #[test]
    fn test_horizontal_rule() {
        let cfg = default_cfg();
        let out = render("---\n", &cfg);
        assert!(out.contains("─"));
    }

    #[test]
    fn test_strip_ansi() {
        let s = "\x1b[1mHello\x1b[0m World";
        assert_eq!(strip_ansi(s), "Hello World");
    }
}
