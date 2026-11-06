use ::cli_support::test_out::SharedOut;
use ::cli_support::glyphs_for_terminal;
use super::serve_command;
use ::cli_support::ServeEnv;
use ::server_core::protocol::ToolRegistry;
use std::io::Cursor;
use std::path::Path;

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

/// Runs `serve` with `input` on stdin; returns (exit code, stdout, stderr).
fn serve(a: &[&str], interactive: bool, input: &str) -> (i32, String, String) {
    let out = SharedOut::default();
    let mut err = Vec::new();
    let tmp = std::env::temp_dir();
    let code = serve_command(
        &args(a),
        Path::new(&tmp),
        ToolRegistry::new(),
        &ServeEnv::default(),
        interactive,
        Cursor::new(input.to_string()),
        out.clone(),
        &mut err,
    );
    (code, out.text(), String::from_utf8(err).unwrap())
}

#[test]
fn with_mcp_it_serves_stdin_until_it_closes() {
    let _measurements = ::repo_state::measurement_test_lock();
    let (code, out, err) = serve(
        &["--mcp"],
        false,
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n",
    );
    assert_eq!(code, 0, "{err}");
    assert_eq!(out, "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n");
}

#[test]
fn without_mcp_it_prints_the_info_text_and_succeeds() {
    let _measurements = ::repo_state::measurement_test_lock();
    let (code, out, err) = serve(&[], false, "");
    assert_eq!(code, 0);
    assert!(out.is_empty());
    assert!(
        err.contains("Use --mcp flag to start the MCP server"),
        "{err}"
    );
}

#[test]
fn on_a_terminal_it_explains_instead_of_waiting() {
    let _measurements = ::repo_state::measurement_test_lock();
    let (code, out, err) = serve(
        &["--mcp"],
        true,
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n",
    );
    assert_eq!(code, 0);
    assert!(out.is_empty());
    assert!(err.contains("you don't run it yourself"), "{err}");
}

#[test]
fn a_bad_option_or_focus_fails_with_the_message() {
    let _measurements = ::repo_state::measurement_test_lock();
    let (code, out, err) = serve(&["--mcp", "--bogus"], false, "");
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(err, "error: unknown option '--bogus'\n");
    let (code, _, err) = serve(&["--mcp", "--focus", "/abs"], false, "");
    assert_eq!(code, 1);
    assert_eq!(
        err,
        format!(
            "{} --focus /abs is an absolute path; give a directory relative to the repository root\n",
            glyphs_for_terminal().err
        )
    );
    let (code, _, err) = serve(&["--mcp", "--focus", "../up"], false, "");
    assert_eq!(code, 1);
    assert!(err.contains("leaves the repository root"), "{err}");
}
