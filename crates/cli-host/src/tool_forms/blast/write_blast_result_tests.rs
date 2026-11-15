use super::write_blast_result::write_blast_result;
use server_core::protocol::{ToolContent, ToolResult};

fn write(text: &str, is_error: bool) -> (i32, String, String) {
    let result = ToolResult { content: vec![ToolContent { kind: "text".into(), text: text.into() }], is_error };
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = write_blast_result(&result, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_tool_error_goes_to_stderr_with_newline() {
    assert_eq!(write("failure", true), (1, "".into(), "failure\n".into()));
}

#[test]
fn zut_tool_error_with_newline_is_not_doubled() {
    assert_eq!(write("failure\n", true), (1, "".into(), "failure\n".into()));
}

#[test]
fn zut_cross_prefixed_text_is_failure() {
    assert_eq!(write("✗ bad", false), (1, "".into(), "✗ bad\n".into()));
}

#[test]
fn zut_cross_prefixed_text_with_newline_is_not_doubled() {
    assert_eq!(write("✗ bad\n", false), (1, "".into(), "✗ bad\n".into()));
}

#[test]
fn zut_success_goes_to_stdout_unchanged() {
    assert_eq!(write("report\n", false), (0, "report\n".into(), "".into()));
}

#[test]
fn zut_success_without_newline_is_not_modified() {
    assert_eq!(write("report", false), (0, "report".into(), "".into()));
}
