//! Fork-shaped search JSON with truncation diagnostics on the separate error stream.

use super::super::support::js_number_text;
use ::search::search::rank::search_results_json;
use ::search::search::rank::SearchResult;
use std::io::{self, Write};

/// Prints the tools-owned JSON array and reports a cut without mixing diagnostics into it.
pub(crate) fn print_query_json(
    results: &[SearchResult],
    truncated: bool,
    limit: f64,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<()> {
    writeln!(out, "{}", search_results_json(results))?;
    if truncated {
        writeln!(
            err,
            "Results truncated at {}; pass --limit to widen.",
            js_number_text(limit)
        )?;
    }
    Ok(())
}
