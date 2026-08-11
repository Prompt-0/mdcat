mod cli;
mod config;
mod input;
mod pager;
mod renderer;

use clap::Parser;
use cli::Cli;
use config::Config;
use renderer::style;

fn main() {
    let cli = Cli::parse();

    // Handle --list-themes before anything else
    if cli.list_themes {
        renderer::codeblock::list_themes();
        return;
    }

    // Load and merge config
    let cfg = Config::load().merge_cli(&cli);

    // Resolve inputs
    let sources = input::resolve_inputs(&cli.files);

    let mut all_output = String::new();
    let multi = sources.len() > 1;

    for src in &sources {
        // File header for multi-file mode
        if multi {
            let label = src.label();
            let border = "─".repeat(cfg.width);
            if cfg.no_color {
                all_output.push_str(&format!("\n── {} ──\n\n", label));
            } else {
                all_output.push_str(&format!(
                    "\n{}{}{}\n{}{}{}\n\n",
                    style::FILE_HEADER, label, style::RESET,
                    style::FILE_HEADER_DIM, border, style::RESET
                ));
            }
        }

        // Read and render
        match input::read_input(src) {
            Ok(content) => {
                let rendered = renderer::render(&content, &cfg);
                all_output.push_str(&rendered);
            }
            Err(e) => {
                eprintln!("mdcat: {e}");
                std::process::exit(1);
            }
        }
    }

    pager::output(&all_output, &cfg);
}
