use super::command_line::command_line;

#[test]
fn zut_plain_path_is_quoted_as_is() {
    let path = format!("/home/u/.local/bin/{}", shared::PROGRAM_NAME);
    assert_eq!(command_line(&path), format!("command = \"{path}\""));
}

#[test]
fn zut_quotes_and_backslashes_are_escaped() {
    assert_eq!(command_line(r#"C:\bin\"t".exe"#), r#"command = "C:\\bin\\\"t\".exe""#);
}

#[test]
fn zut_control_characters_are_unicode_escapes() {
    assert_eq!(command_line("a\u{1}b"), r#"command = "a\u0001b""#);
    assert_eq!(command_line("a\tb"), r#"command = "a\u0009b""#);
    assert_eq!(command_line("a\u{7F}"), r#"command = "a\u007F""#);
}
