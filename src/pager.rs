use is_terminal::IsTerminal;
use std::io::Write;
use std::process::{Command, Stdio};
use crate::config::ResolvedConfig;

/// Write rendered content to output: paged if stdout is a TTY, raw otherwise.
/// When paging, behaves like `bat`: mouse support, UTF-8, ANSI colors.
pub fn output(content: &str, cfg: &ResolvedConfig) {
    let use_pager = !cfg.no_pager && std::io::stdout().is_terminal();

    if !use_pager {
        print!("{content}");
        return;
    }

    // Resolve pager command: MDCAT_PAGER > PAGER > "less"
    let pager_cmd = std::env::var("MDCAT_PAGER")
        .or_else(|_| std::env::var("PAGER"))
        .unwrap_or_else(|_| "less".into());

    let result = build_pager_command(&pager_cmd).spawn();

    match result {
        Ok(mut child) => {
            if let Some(stdin) = child.stdin.as_mut() {
                // Ignore SIGPIPE errors (user pressed q in less)
                let _ = stdin.write_all(content.as_bytes());
            }
            let _ = child.wait();
        }
        Err(_) => {
            // Pager unavailable — fall back to raw stdout
            print!("{content}");
        }
    }
}

/// Build a pager Command configured like bat:
///   - `less`: adds --RAW-CONTROL-CHARS, --quit-if-one-screen, LESSCHARSET=utf-8,
///             and --mouse --wheel-lines=3 when less ≥ 581
///   - other pagers: passed as-is with no extra args
fn build_pager_command(pager_cmd: &str) -> Command {
    let mut cmd = Command::new(pager_cmd);
    cmd.stdin(Stdio::piped());

    let is_less = pager_cmd == "less"
        || pager_cmd.ends_with("/less")
        || pager_cmd.contains("less ");

    if is_less {
        // Core flags — same as bat
        cmd.arg("--RAW-CONTROL-CHARS");       // -R  interpret ANSI sequences
        cmd.arg("--quit-if-one-screen");      // -F  exit if content fits one screen
        cmd.arg("--no-init");                 // -X  don't clear screen on exit
        cmd.arg("--mouse");                   // enable mouse wheel scrolling
        cmd.arg("--wheel-lines=3");           // 3 lines per wheel tick (bat default)

        // UTF-8 charset for correct Unicode box-drawing and emoji
        cmd.env("LESSCHARSET", "utf-8");
    }

    cmd
}


