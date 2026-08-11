use std::path::PathBuf;
use serde::Deserialize;
use crate::cli::Cli;

/// Raw config deserialized from config.toml (all fields optional).
#[derive(Debug, Deserialize, Default)]
pub struct Config {
    pub theme: Option<String>,
    pub width: Option<usize>,
    pub line_numbers: Option<bool>,
    pub no_pager: Option<bool>,
    pub no_color: Option<bool>,
}

/// Fully resolved config after merging file + CLI.
#[derive(Debug, Clone)]
pub struct ResolvedConfig {
    pub theme: String,
    pub width: usize,
    pub line_numbers: bool,
    pub no_pager: bool,
    pub no_color: bool,
    pub plain: bool,
}

impl Config {
    /// Load config following the XDG Base Directory Specification.
    /// Searches XDG_CONFIG_HOME first, then each dir in XDG_CONFIG_DIRS.
    /// Silently falls back to defaults on missing file or parse error.
    pub fn load() -> Self {
        Self::xdg_config_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| toml::from_str(&s).ok())
            .unwrap_or_default()
    }

    /// Resolve the config file path per the XDG Base Directory Specification:
    /// https://specifications.freedesktop.org/basedir-spec/latest/
    fn xdg_config_path() -> Option<PathBuf> {
        // 1. $XDG_CONFIG_HOME/mdcat/config.toml
        //    Must be absolute; if unset/empty, fall back to $HOME/.config
        let xdg_home = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| dirs::home_dir().map(|h| h.join(".config")));

        if let Some(base) = xdg_home {
            let candidate = base.join("mdcat/config.toml");
            if candidate.exists() {
                return Some(candidate);
            }
        }

        // 2. $XDG_CONFIG_DIRS (colon-separated list of absolute paths)
        //    If unset, default to /etc/xdg. Relative paths are ignored per spec.
        let dirs_var = std::env::var("XDG_CONFIG_DIRS")
            .unwrap_or_else(|_| "/etc/xdg".into());

        for dir in dirs_var.split(':') {
            let p = PathBuf::from(dir);
            if p.is_absolute() {
                let candidate = p.join("mdcat/config.toml");
                if candidate.exists() {
                    return Some(candidate);
                }
            }
        }

        None
    }

    /// Merge config file values with CLI overrides.
    /// Priority: CLI flags > XDG_CONFIG_HOME config > XDG_CONFIG_DIRS config > built-in defaults.
    pub fn merge_cli(self, cli: &Cli) -> ResolvedConfig {
        ResolvedConfig {
            theme: cli.theme.clone()
                .or(self.theme)
                .unwrap_or_else(|| "Monokai Extended".into()),
            width: cli.width
                .or(self.width)
                .unwrap_or_else(terminal_width),
            // Line numbers are ON by default; --no-line-numbers disables them
            line_numbers: !cli.no_line_numbers
                && self.line_numbers.unwrap_or(true),
            no_pager: cli.no_pager || self.no_pager.unwrap_or(false),
            no_color: cli.no_color || self.no_color.unwrap_or(false),
            plain: cli.plain,
        }
    }
}

fn terminal_width() -> usize {
    use terminal_size::{terminal_size, Width};
    terminal_size()
        .map(|(Width(w), _)| w as usize)
        .unwrap_or(80)
        .min(120)
}
