//! `remove_toml_mcp_entry`: take our `codegraph` entry out of Codex's `config.toml` text.

use super::{command_line::command_line, header::HEADER};

/// `text` without the entry (its header up to the next line starting with `[` after trimming, or the end) and
/// the one blank line before it, if there is one; None when there is no entry or its command line is not `command`'s.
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
