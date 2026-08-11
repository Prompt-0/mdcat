//! ANSI escape code constants for all markdown elements.
//! All sequences use the standard SGR (Select Graphic Rendition) codes.

// Reset
pub const RESET: &str = "\x1b[0m";

// Heading styles
pub const H1: &str = "\x1b[1;35m";      // Bold Magenta
pub const H2: &str = "\x1b[1;36m";      // Bold Cyan
pub const H3: &str = "\x1b[1;33m";      // Bold Yellow
pub const H4: &str = "\x1b[1;34m";      // Bold Blue
pub const H5: &str = "\x1b[1;32m";      // Bold Green
pub const H6: &str = "\x1b[1m";         // Bold

// Inline styles
pub const BOLD: &str = "\x1b[1m";
pub const ITALIC: &str = "\x1b[3m";
pub const STRIKETHROUGH: &str = "\x1b[9m";
pub const INLINE_CODE: &str = "\x1b[33m\x1b[2m"; // Yellow + dim

// Structural elements
pub const DIM: &str = "\x1b[2m";
pub const BLOCKQUOTE: &str = "\x1b[2;3m"; // Dim + Italic

// Links
pub const LINK_TEXT: &str = "\x1b[4;34m"; // Underline + Blue
pub const LINK_URL: &str = "\x1b[2;34m";  // Dim Blue

// List bullets by depth (0-indexed, wraps at 3)
pub const BULLET_COLORS: [&str; 3] = [
    "\x1b[36m", // Cyan
    "\x1b[34m", // Blue
    "\x1b[35m", // Magenta
];
pub const BULLETS: [&str; 3] = ["•", "◦", "▸"];

// Task list
pub const TASK_DONE: &str = "\x1b[32m";   // Green
pub const TASK_TODO: &str = "\x1b[31m";   // Red

// Borders / rules
pub const BORDER: &str = "\x1b[2m";       // Dim

// Code block chrome
pub const CODE_CHROME: &str = "\x1b[2m";  // Dim
pub const LINE_NUM: &str = "\x1b[2;33m";  // Dim Yellow

// File header (multi-file mode)
pub const FILE_HEADER: &str = "\x1b[1;37m"; // Bold White
pub const FILE_HEADER_DIM: &str = "\x1b[2m"; // Dim

/// Box-drawing characters for tables
pub struct TableChars;
impl TableChars {
    pub const TOP_LEFT: &'static str = "┌";
    pub const TOP_RIGHT: &'static str = "┐";
    pub const BOT_LEFT: &'static str = "└";
    pub const BOT_RIGHT: &'static str = "┘";
    pub const TOP_MID: &'static str = "┬";
    pub const BOT_MID: &'static str = "┴";
    pub const LEFT_MID: &'static str = "├";
    pub const RIGHT_MID: &'static str = "┤";
    pub const CROSS: &'static str = "┼";
    pub const HORIZ: &'static str = "─";
    pub const VERT: &'static str = "│";
}

/// Heading level to style string.
pub fn heading_style(level: u8) -> &'static str {
    match level {
        1 => H1,
        2 => H2,
        3 => H3,
        4 => H4,
        5 => H5,
        _ => H6,
    }
}

/// Heading level to border character.
pub fn heading_border_char(level: u8) -> &'static str {
    match level {
        1 => "═",
        _ => "─",
    }
}
