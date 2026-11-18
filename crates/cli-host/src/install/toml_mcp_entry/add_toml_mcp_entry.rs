//! `add_toml_mcp_entry`: append the `codegraph` entry to Codex's `config.toml` text.

use super::{command_line::command_line, header::HEADER};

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
