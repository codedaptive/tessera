//! `remove_toml_mcp_entry`: take our `codegraph` entry out of Codex's `config.toml` text.

use super::{
    command_line::command_line, entry_path::ENTRY_PATH, line_kind::LineKind, line_kinds::line_kinds,
    table_header::table_header,
};

/// `text` without the entry and the one blank line before it, if there is one. The entry is the table header whose
/// key path is exactly `mcp_servers.codegraph` (read as `table_header` reads it; a subtable never matches) up to the
/// next line outside a multi-line value that starts with `[` after trimming, or the end. The header and the command
/// line count only outside a multi-line value, as `line_kinds` reads them. None when there is no such table or no
/// line of it outside a value is `command`'s command line.
pub fn remove_toml_mcp_entry(text: &str, command: &str) -> Option<String> {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let kinds = line_kinds(lines.iter().copied());
    let start = (0..lines.len())
        .find(|&i| kinds[i] == LineKind::Header && table_header(lines[i]).is_some_and(|keys| keys == ENTRY_PATH))?;
    let end = (start + 1..lines.len()).find(|&i| kinds[i] == LineKind::Header).unwrap_or(lines.len());
    let ours = command_line(command);
    if !(start + 1..end).any(|i| kinds[i] == LineKind::Plain && lines[i].trim() == ours) {
        return None;
    }
    let from = if start > 0 && lines[start - 1].trim().is_empty() { start - 1 } else { start };
    Some(lines[..from].iter().chain(&lines[end..]).copied().collect())
}
