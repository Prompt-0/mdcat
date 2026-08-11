//! Box-drawn table renderer for GFM tables.

use crate::renderer::style::TableChars as TC;

/// Render a markdown table given rows of cells (all as plain strings).
/// `header_row` is the index of the header row (typically 0).
pub fn render(rows: &[Vec<String>]) -> String {
    if rows.is_empty() {
        return String::new();
    }

    // Compute column widths
    let ncols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut col_widths: Vec<usize> = vec![0; ncols];
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            // visible_len strips ANSI escapes for width calculation
            let vlen = visible_len(cell);
            if vlen > col_widths[i] {
                col_widths[i] = vlen;
            }
        }
    }
    // Minimum cell padding
    for w in &mut col_widths {
        if *w < 3 {
            *w = 3;
        }
    }

    let mut out = String::new();
    out.push('\n');

    // Top border: ┌──────┬──────┐
    out.push_str(&top_border(&col_widths));

    for (row_idx, row) in rows.iter().enumerate() {
        // Data row
        out.push_str(TC::VERT);
        for (col_idx, width) in col_widths.iter().enumerate() {
            let cell = row.get(col_idx).map(|s| s.as_str()).unwrap_or("");
            let vlen = visible_len(cell);
            let pad = width.saturating_sub(vlen);
            if row_idx == 0 {
                // Header: bold
                out.push_str(&format!(" \x1b[1m{}{}\x1b[0m ", cell, " ".repeat(pad)));
            } else {
                out.push_str(&format!(" {}{} ", cell, " ".repeat(pad)));
            }
            out.push_str(TC::VERT);
        }
        out.push('\n');

        // After header row: mid-border ├──────┼──────┤
        if row_idx == 0 {
            out.push_str(&mid_border(&col_widths));
        }
    }

    // Bottom border: └──────┴──────┘
    out.push_str(&bot_border(&col_widths));
    out.push('\n');
    out
}

fn top_border(widths: &[usize]) -> String {
    let mut s = TC::TOP_LEFT.to_string();
    for (i, &w) in widths.iter().enumerate() {
        s.push_str(&TC::HORIZ.repeat(w + 2));
        if i + 1 < widths.len() {
            s.push_str(TC::TOP_MID);
        }
    }
    s.push_str(TC::TOP_RIGHT);
    s.push('\n');
    s
}

fn mid_border(widths: &[usize]) -> String {
    let mut s = TC::LEFT_MID.to_string();
    for (i, &w) in widths.iter().enumerate() {
        s.push_str(&TC::HORIZ.repeat(w + 2));
        if i + 1 < widths.len() {
            s.push_str(TC::CROSS);
        }
    }
    s.push_str(TC::RIGHT_MID);
    s.push('\n');
    s
}

fn bot_border(widths: &[usize]) -> String {
    let mut s = TC::BOT_LEFT.to_string();
    for (i, &w) in widths.iter().enumerate() {
        s.push_str(&TC::HORIZ.repeat(w + 2));
        if i + 1 < widths.len() {
            s.push_str(TC::BOT_MID);
        }
    }
    s.push_str(TC::BOT_RIGHT);
    s.push('\n');
    s
}

/// Compute visible length of a string, ignoring ANSI escape sequences.
pub fn visible_len(s: &str) -> usize {
    let mut len = 0;
    let mut in_escape = false;
    for ch in s.chars() {
        if ch == '\x1b' {
            in_escape = true;
        } else if in_escape {
            if ch == 'm' {
                in_escape = false;
            }
        } else {
            len += 1;
        }
    }
    len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_table_has_box_chars() {
        let rows = vec![
            vec!["Name".into(), "Age".into()],
            vec!["Alice".into(), "30".into()],
        ];
        let out = render(&rows);
        assert!(out.contains("┌"));
        assert!(out.contains("┬"));
        assert!(out.contains("┐"));
        assert!(out.contains("├"));
        assert!(out.contains("┼"));
        assert!(out.contains("┤"));
        assert!(out.contains("└"));
        assert!(out.contains("┴"));
        assert!(out.contains("┘"));
        assert!(out.contains("│"));
    }

    #[test]
    fn test_table_contains_data() {
        let rows = vec![
            vec!["Header".into()],
            vec!["Cell".into()],
        ];
        let out = render(&rows);
        assert!(out.contains("Header"));
        assert!(out.contains("Cell"));
    }

    #[test]
    fn test_visible_len_strips_ansi() {
        assert_eq!(visible_len("\x1b[1mHello\x1b[0m"), 5);
        assert_eq!(visible_len("plain"), 5);
        assert_eq!(visible_len(""), 0);
    }
}
