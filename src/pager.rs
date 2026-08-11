use is_terminal::IsTerminal;
use std::io::Write;
use crate::config::ResolvedConfig;

/// Write rendered content to output: paged if stdout is a TTY, raw otherwise.
pub fn output(content: &str, cfg: &ResolvedConfig) {
    let use_pager = !cfg.no_pager && std::io::stdout().is_terminal();

    if !use_pager {
        print!("{content}");
        return;
    }

    // Respect $PAGER env var; fall back to `less`, then `more`, then raw.
    let pager_cmd = std::env::var("PAGER").unwrap_or_else(|_| "less".into());

    // Build args: less gets -R (raw ANSI) -F (quit-if-one-screen) -X (no clear on exit)
    let pager_args: Vec<&str> = if pager_cmd.contains("less") {
        vec!["-R", "-F", "-X"]
    } else {
        vec![]
    };

    let result = std::process::Command::new(&pager_cmd)
        .args(&pager_args)
        .stdin(std::process::Stdio::piped())
        .spawn();

    match result {
        Ok(mut child) => {
            if let Some(stdin) = child.stdin.as_mut() {
                let _ = stdin.write_all(content.as_bytes());
            }
            let _ = child.wait();
        }
        Err(_) => {
            // Pager not available — fall back to raw stdout
            print!("{content}");
        }
    }
}
