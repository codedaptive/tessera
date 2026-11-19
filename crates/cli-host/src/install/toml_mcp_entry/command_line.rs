//! `command_line`: the entry's command line, written by add and matched by remove.

/// `command = "<command>"` with the value as a TOML basic string.
pub(crate) fn command_line(command: &str) -> String {
    let mut escaped = String::new();
    for c in command.chars() {
        match c {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            c if c.is_control() => escaped.push_str(&format!("\\u{:04X}", c as u32)),
            c => escaped.push(c),
        }
    }
    format!("command = \"{escaped}\"")
}
