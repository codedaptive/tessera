//! `remove_toml_mcp_entry`: take our `codegraph` entry out of Codex's `config.toml` text.

use super::{command_line::command_line, entry_path::ENTRY_PATH, table_header::table_header, value_lines::value_lines};

/// `text` without the entry and the one blank line before it, if there is one. The entry is the table header whose
/// key path is exactly `mcp_servers.codegraph` (read as `table_header` reads it; a subtable never matches, nor a
/// line inside a multi-line value as `value_lines` reads them) up to the next line starting with `[` after trimming,
/// or the end. None when there is no such table or its command line is not `command`'s.
pub fn remove_toml_mcp_entry(text: &str, command: &str) -> Option<String> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let start = lines
        .iter()
        .zip(value_lines(lines.iter().copied()))
        .position(|(line, in_value)| !in_value && table_header(line).is_some_and(|keys| keys == ENTRY_PATH))?;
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
