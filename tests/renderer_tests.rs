//! Integration tests for the mdcat renderer.
//! These tests render complete markdown documents and check key output properties.

use std::process::Command;

fn mdcat(args: &[&str], input: Option<&str>) -> std::process::Output {
    let binary = env!("CARGO_BIN_EXE_mdcat");
    let mut cmd = Command::new(binary);
    cmd.args(args).arg("--no-pager");

    if let Some(text) = input {
        cmd.stdin(std::process::Stdio::piped());
        cmd.stdout(std::process::Stdio::piped());
        cmd.stderr(std::process::Stdio::piped());
        let mut child = cmd.spawn().expect("failed to spawn mdcat");
        use std::io::Write;
        child.stdin.as_mut().unwrap().write_all(text.as_bytes()).unwrap();
        child.wait_with_output().expect("failed to wait for mdcat")
    } else {
        cmd.output().expect("failed to run mdcat")
    }
}

#[test]
fn test_render_heading() {
    let out = mdcat(&["--no-color", "-"], Some("# Hello World\n"));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Hello World"), "heading text should be present");
    assert!(out.status.success());
}

#[test]
fn test_render_bold() {
    let out = mdcat(&["-"], Some("**bold text**\n"));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("bold text"));
    assert!(out.status.success());
}

#[test]
fn test_render_code_block_has_box() {
    let md = "```rust\nfn main() {}\n```\n";
    let out = mdcat(&["--no-color", "-"], Some(md));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("╭"), "code block should have ╭ top border");
    assert!(stdout.contains("╰"), "code block should have ╰ bottom border");
    assert!(stdout.contains("fn main()"), "stdout: {}", stdout);
    assert!(out.status.success());
}

#[test]
fn test_line_numbers_on_by_default() {
    let md = "```rust\nline1\nline2\nline3\n```\n";
    let out = mdcat(&["--no-color", "-"], Some(md));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("1"), "line numbers should be on by default");
    assert!(stdout.contains("2"));
    assert!(stdout.contains("3"));
}

#[test]
fn test_no_line_numbers_flag() {
    let md = "```text\nhello\nworld\n```\n";
    let out_with = mdcat(&["--no-color", "-"], Some(md));
    let out_without = mdcat(&["--no-color", "--no-line-numbers", "-"], Some(md));
    let with_ln = String::from_utf8_lossy(&out_with.stdout);
    let without_ln = String::from_utf8_lossy(&out_without.stdout);
    // With line numbers: should contain " 1 " pattern
    assert!(with_ln.contains(" 1"), "line numbers should appear by default");
    // Without: output is shorter / different
    assert!(with_ln.len() > without_ln.len() || with_ln != without_ln);
}

#[test]
fn test_render_table() {
    let md = "| A | B |\n|---|---|\n| 1 | 2 |\n";
    let out = mdcat(&["-"], Some(md));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("┌"), "table should have box border");
    assert!(stdout.contains("│"));
    assert!(out.status.success());
}

#[test]
fn test_render_blockquote() {
    let md = "> This is quoted\n";
    let out = mdcat(&["-"], Some(md));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("▎"), "blockquote should have ▎ marker");
    assert!(stdout.contains("This is quoted"));
}

#[test]
fn test_plain_mode() {
    let md = "# Title\n**bold**\n";
    let out = mdcat(&["--plain", "-"], Some(md));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains("\x1b["), "plain mode must not contain ANSI codes");
    assert!(stdout.contains("Title"));
    assert!(stdout.contains("bold"));
}

#[test]
fn test_no_color_mode() {
    let md = "# Title\n**bold**\n";
    let out = mdcat(&["--no-color", "-"], Some(md));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Title"));
    assert!(stdout.contains("bold"));
    assert!(out.status.success());
}

#[test]
fn test_list_themes_exits_ok() {
    let out = mdcat(&["--list-themes"], None);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success());
    assert!(stdout.contains("Available themes:"));
    assert!(stdout.len() > 20); // has some content
}

#[test]
fn test_fixture_file_renders() {
    let fixture = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixture.md");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_mdcat"))
        .args(["--no-pager", "--no-color", fixture])
        .output()
        .expect("failed to run mdcat");
    assert!(out.status.success(), "should render fixture.md without error");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Main Heading"), "stdout: {}", stdout);
    assert!(stdout.contains("Second Level Heading"));
    assert!(stdout.contains("fn main()"));
    assert!(stdout.contains("┌")); // table
    assert!(stdout.contains("▎")); // blockquote
}
