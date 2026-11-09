//! Script-visible indexing summaries: the fork's clack log lines without clack's frame and colour.

use super::{format_number as number, print_index_errors, print_index_warnings};
use ::cli_support::format_duration;
use ::cli_support::Glyphs;
use ::shared::Severity;
use ::index::IndexResult;
use std::io::{self, Write};

/// Prints the fork's result branches. The command maintains `errors.log` separately before this call.
/// Unsupported-extension detail is omitted even when the result supplies it; no local rescan is performed.
pub(crate) fn print_index_result(
    r: &IndexResult, project: bool, g: &Glyphs, out: &mut dyn Write,
) -> io::Result<()> {
    let has_errors = r.files_errored > 0;
    if !r.success && !has_errors && r.files_indexed == 0 {
        let message = r.errors.iter().find(|e| e.severity == Severity::Error)
            .map(|e| e.message.clone())
            .unwrap_or_else(|| format!("Indexing failed {} no further details available", g.dash));
        return writeln!(out, "{} {message}", g.err);
    }
    if r.files_indexed > 0 {
        let errors = if has_errors { format!(" ({} could not be parsed)", number(r.files_errored)) } else { String::new() };
        writeln!(out, "{} Indexed {} files{errors}", g.ok, number(r.files_indexed))?;
        writeln!(out, "{} {} nodes, {} edges in {}", g.info, number(r.nodes_created),
            number(r.edges_created), format_duration(r.timings.total_ms.max(0.0) as u64))?;
        print_index_warnings(&r.errors, g, out)?;
    } else if has_errors {
        writeln!(out, "{} Indexing failed {} all {} files had errors", g.err, g.dash, number(r.files_errored))?;
    } else if r.files_unsupported > 0 {
        writeln!(out, "{} No supported source files found {} {} file(s) present, none in a language CodeGraph indexes",
            g.warn, g.dash, number(r.files_unsupported))?;
        writeln!(out, "{} CodeGraph is inactive for this workspace — searches will return nothing. Use your own file tools here.", g.info)?;
    } else {
        writeln!(out, "{} No files found to index", g.warn)?;
    }
    print_index_errors(r, project, g, out)
}
