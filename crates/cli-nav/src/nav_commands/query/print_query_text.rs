//! Plain CLI query output, without relevance scores.

use super::super::support::js_number_text;
use crate::cli::Glyphs;
use crate::tools::search::rank::SearchResult;
use std::io::{self, Write};

/// Prints each result's kind, location and optional signature, or a single miss line.
pub(crate) fn print_query_text(
    search: &str,
    results: &[SearchResult],
    truncated: bool,
    limit: f64,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    if results.is_empty() {
        return writeln!(out, "{} No results found for \"{search}\"", glyphs.info);
    }
    writeln!(out, "\nSearch Results for \"{search}\":\n")?;
    for result in results {
        let node = &result.node;
        writeln!(out, "{:<12}{}", node.kind.to_string(), node.name)?;
        writeln!(out, "  {}:{}", node.file_path, node.start_line)?;
        if let Some(signature) = node.signature.as_deref().filter(|value| !value.is_empty()) {
            writeln!(out, "  {signature}")?;
        }
        writeln!(out)?;
    }
    if truncated {
        writeln!(
            out,
            "Results truncated at {}; pass --limit to widen.",
            js_number_text(limit)
        )?;
    }
    Ok(())
}
