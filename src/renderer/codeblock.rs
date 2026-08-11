//! Syntax-highlighted code block renderer using syntect.

use syntect::easy::HighlightLines;
use syntect::highlighting::ThemeSet;
use syntect::parsing::SyntaxSet;
use syntect::util::as_24_bit_terminal_escaped;

use crate::renderer::style;

/// Render a fenced code block with optional syntax highlighting and line numbers.
///
/// # Arguments
/// * `code`         - The code content (without surrounding fences)
/// * `lang`         - Optional language hint from the fence (e.g. "rust", "python")
/// * `theme_name`   - syntect theme name (e.g. "Monokai Extended")
/// * `line_numbers` - Whether to show line numbers
/// * `width`        - Terminal column width for the box
pub fn render(
    code: &str,
    lang: Option<&str>,
    theme_name: &str,
    line_numbers: bool,
    width: usize,
    no_color: bool,
) -> String {
    if no_color {
        return render_plain(code, lang, line_numbers, width);
    }

    let ss = SyntaxSet::load_defaults_newlines();
    let ts = ThemeSet::load_defaults();

    let syntax = lang
        .and_then(|l| ss.find_syntax_by_token(l))
        .unwrap_or_else(|| ss.find_syntax_plain_text());

    let theme = ts.themes.get(theme_name)
        .or_else(|| ts.themes.get("Monokai Extended"))
        .or_else(|| ts.themes.values().next())
        .expect("syntect has at least one built-in theme");

    let mut hl = HighlightLines::new(syntax, theme);

    let lang_label = lang.unwrap_or("text");
    let inner_width = width.saturating_sub(4); // 2 for border + 1 space each side
    let ln_width = if line_numbers {
        code.lines().count().to_string().len().max(2)
    } else {
        0
    };

    let top_border = build_top_border(lang_label, inner_width);
    let bot_border = build_bot_border(inner_width);

    let mut out = String::new();
    out.push('\n');
    out.push_str(&format!("{}{}{}\n", style::CODE_CHROME, top_border, style::RESET));

    for (idx, line) in code.lines().enumerate() {
        let ranges = hl.highlight_line(line, &ss).unwrap_or_default();
        let highlighted = as_24_bit_terminal_escaped(&ranges, false);

        if line_numbers {
            let ln = idx + 1;
            out.push_str(&format!(
                " {}{:>width$}{} {}{}\n",
                style::LINE_NUM, ln, style::RESET,
                highlighted, style::RESET,
                width = ln_width,
            ));
        } else {
            out.push_str(&format!("  {}{}\n", highlighted, style::RESET));
        }
    }

    out.push_str(&format!("{}{}{}\n", style::CODE_CHROME, bot_border, style::RESET));
    out
}

fn render_plain(code: &str, lang: Option<&str>, line_numbers: bool, width: usize) -> String {
    let lang_label = lang.unwrap_or("text");
    let inner_width = width.saturating_sub(4);
    let ln_width = if line_numbers {
        code.lines().count().to_string().len().max(2)
    } else {
        0
    };

    let top_border = build_top_border(lang_label, inner_width);
    let bot_border = build_bot_border(inner_width);

    let mut out = String::new();
    out.push('\n');
    out.push_str(&format!("{}\n", top_border));
    for (idx, line) in code.lines().enumerate() {
        if line_numbers {
            out.push_str(&format!(" {:>width$} {}\n", idx + 1, line, width = ln_width));
        } else {
            out.push_str(&format!("  {}\n", line));
        }
    }
    out.push_str(&format!("{}\n", bot_border));
    out
}

fn build_top_border(lang: &str, inner_width: usize) -> String {
    // ╭─ rust ─────────────────╮
    let label = format!(" {} ", lang);
    let label_len = label.chars().count() + 2; // "─ " prefix + " ─" suffix
    let fill = inner_width.saturating_sub(label_len);
    format!("╭─{}{}{}╮", label, "─".repeat(fill), "")
        .chars().take(inner_width + 2).collect::<String>()
        // Simpler: build it directly
        .chars().collect()
}

fn build_bot_border(inner_width: usize) -> String {
    format!("╰{}╯", "─".repeat(inner_width))
}

/// List all available syntect themes.
pub fn list_themes() {
    let ts = ThemeSet::load_defaults();
    let mut names: Vec<&str> = ts.themes.keys().map(|s| s.as_str()).collect();
    names.sort_unstable();
    println!("Available themes:");
    for name in names {
        println!("  {}", name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_plain_no_color() {
        let out = render("fn main() {}", Some("rust"), "Monokai Extended", false, 80, true);
        assert!(out.contains("fn main()"));
        assert!(out.contains("╭"));
        assert!(out.contains("╰"));
    }

    #[test]
    fn test_render_with_line_numbers() {
        let out = render("line1\nline2\nline3", Some("text"), "Monokai Extended", true, 80, true);
        assert!(out.contains(" 1"));
        assert!(out.contains(" 2"));
        assert!(out.contains(" 3"));
    }

    #[test]
    fn test_render_without_line_numbers() {
        let out = render("line1\nline2", Some("text"), "Monokai Extended", false, 80, true);
        // Should not contain line numbers like " 1 " pattern
        assert!(!out.contains(" 1 line1"));
    }

    #[test]
    fn test_render_unknown_lang_falls_back_to_plain() {
        // Should not panic on unknown lang
        let out = render("hello world", Some("unknownlang"), "Monokai Extended", true, 80, true);
        assert!(out.contains("hello world"));
    }
}
