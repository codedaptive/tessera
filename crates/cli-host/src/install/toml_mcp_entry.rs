//! The `codegraph` MCP entry in Codex's `config.toml`: detect, add and remove it as exact text edits (rule 5), so
//! every other line of the user's file stays byte for byte. The three functions are one entry's add, find and
//! remove, kept together so the block's text is written and matched in one place.

const HEADER: &str = "[mcp_servers.codegraph]";

/// True when a line, trimmed, is the entry's table header.
pub fn has_toml_codegraph_entry(text: &str) -> bool {
    text.lines().any(|line| line.trim() == HEADER)
}

/// `text` with the entry added at the end: a non-empty text first gets a final newline if it lacks one, then one
/// blank line, then the block; an empty text gets the block alone.
pub fn add_toml_mcp_entry(text: &str, command: &str) -> String {
    let mut out = text.to_owned();
    if !out.is_empty() {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
    }
    out.push_str(HEADER);
    out.push('\n');
    out.push_str(&command_line(command));
    out.push_str("\nargs = [\"serve\", \"--mcp\"]\n");
    out
}

/// `text` without the entry (its header up to the next line starting with `[` after trimming, or the end) and
/// exactly one blank line before it; None when there is no entry or its command line is not `command`'s.
pub fn remove_toml_mcp_entry(text: &str, command: &str) -> Option<String> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let start = lines.iter().position(|line| line.trim() == HEADER)?;
    let end = lines[start + 1..]
        .iter()
        .position(|line| line.trim_start().starts_with('['))
        .map_or(lines.len(), |offset| start + 1 + offset);
    let ours = command_line(command);
    if !lines[start + 1..end].iter().any(|line| line.trim() == ours) {
        return None;
    }
    let from = if start > 0 && lines[start - 1].trim().is_empty() { start - 1 } else { start };
    Some(lines[..from].iter().chain(&lines[end..]).copied().collect())
}

/// `command = "<command>"` with the value as a TOML basic string.
fn command_line(command: &str) -> String {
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
