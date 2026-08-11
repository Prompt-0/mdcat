use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "mdcat",
    about = "A rich terminal Markdown viewer",
    long_about = "Render Markdown files with rich ANSI styling, syntax-highlighted \
                  code blocks, box-drawn tables, and smart paging.\n\n\
                  Pass '-' as a filename to read from stdin explicitly, or omit \
                  all filenames to read stdin automatically.",
    version,
    author
)]
pub struct Cli {
    /// Markdown files to render (omit or pass '-' to read from stdin)
    #[arg(value_name = "FILE")]
    pub files: Vec<String>,

    /// Syntax highlight theme for code blocks (e.g. Dracula, Monokai, Nord)
    #[arg(long, short = 't', value_name = "THEME")]
    pub theme: Option<String>,

    /// List all available syntax highlight themes and exit
    #[arg(long)]
    pub list_themes: bool,

    /// Wrap text at this column width (default: terminal width, max 120)
    #[arg(long, short = 'w', value_name = "COLUMNS")]
    pub width: Option<usize>,

    /// Hide line numbers in code blocks (shown by default)
    #[arg(long, short = 'N')]
    pub no_line_numbers: bool,

    /// Strip all formatting and output plain text
    #[arg(long, short = 'p')]
    pub plain: bool,

    /// Disable ANSI color output
    #[arg(long, env = "NO_COLOR")]
    pub no_color: bool,

    /// Don't pipe output through a pager
    #[arg(long)]
    pub no_pager: bool,
}
