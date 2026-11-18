//! `has_toml_codegraph_entry`: whether Codex's `config.toml` text has the `codegraph` entry.

use super::header::HEADER;

/// True when a line, trimmed, is the entry's table header.
pub fn has_toml_codegraph_entry(text: &str) -> bool {
    text.lines().any(|line| line.trim() == HEADER)
}
