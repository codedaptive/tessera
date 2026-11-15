use super::write_suspects_result::write_suspects_result;
use server_core::protocol::{ToolContent, ToolResult};

fn write(text: &str, is_error: bool) -> (i32, String, String) {
    let result = ToolResult { content: vec![ToolContent { kind: "text".into(), text: text.into() }], is_error };
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = write_suspects_result(&result, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_tool_error_gets_suspects_failed_prefix() {
    assert_eq!(write("failure", true), (1, "".into(), "✗ suspects failed: failure\n".into()));
}

#[test]
fn zut_tool_error_appends_newline_to_existing_newline() {
    assert_eq!(write("failure\n", true), (1, "".into(), "✗ suspects failed: failure\n\n".into()));
}

#[test]
fn zut_cross_prefixed_text_is_failure() {
    assert_eq!(write("✗ bad", false), (1, "".into(), "✗ bad\n".into()));
}

#[test]
fn zut_cross_prefixed_text_appends_newline_to_existing_newline() {
    assert_eq!(write("✗ bad\n", false), (1, "".into(), "✗ bad\n\n".into()));
}

#[test]
fn zut_success_goes_to_stdout_with_newline() {
    assert_eq!(write("report", false), (0, "report\n".into(), "".into()));
}

#[test]
fn zut_success_appends_newline_to_existing_newline() {
    assert_eq!(write("report\n", false), (0, "report\n\n".into(), "".into()));
}
