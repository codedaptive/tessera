//! CLI query output, without relevance scores.

use super::super::support::js_number_text;
use crate::cli::Glyphs;
use crate::tools::search::rank::SearchResult;
use std::io::{self, Write};

/// Paints the fork's text spans (`codegraph.ts:1541-1564` at `4fdda779`).
pub(crate) fn print_query_text(
    search: &str,
    results: &[SearchResult],
    truncated: bool,
    limit: f64,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> io::Result<()> {
    let c = &glyphs.colors;
    if results.is_empty() {
        return writeln!(
            out,
            "{} No results found for \"{search}\"",
            c.paint(c.blue, glyphs.info)
        );
    }
    writeln!(
        out,
        "{}",
        c.paint(c.bold, &format!("\nSearch Results for \"{search}\":\n"))
    )?;
    for result in results {
        let node = &result.node;
        writeln!(
            out,
            "{}{}",
            c.paint(c.cyan, &format!("{:<12}", node.kind.to_string())),
            c.paint(c.white, &node.name)
        )?;
        writeln!(
            out,
            "{}",
            c.paint(c.dim, &format!("  {}:{}", node.file_path, node.start_line))
        )?;
        if let Some(signature) = node.signature.as_deref().filter(|value| !value.is_empty()) {
            writeln!(out, "{}", c.paint(c.dim, &format!("  {signature}")))?;
        }
        writeln!(out)?;
    }
    if truncated {
        writeln!(
            out,
            "{}",
            c.paint(
                c.dim,
                &format!(
                    "Results truncated at {}; pass --limit to widen.",
                    js_number_text(limit)
                )
            )
        )?;
    }
    Ok(())
}
