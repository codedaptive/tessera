//! Script-visible sync summaries, with unsuccessful owner results kept off the success path.

use ::cli_support::format_duration;
use crate::index_support::format_number;
use ::cli_support::Glyphs;
use ::index::ResolutionOutcome;
use ::index::SyncResult;
use std::io::{self, Write};

/// Prints owner warnings and the pinned success summary, or returns a failure for the command's diagnostic.
/// Pending-reference output waits for the owner's pending-only recovery contract.
pub(super) fn print_sync_result(result: &SyncResult, g: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> io::Result<()> {
    for warning in &result.warnings { writeln!(err, "{} {warning}", g.warn)?; }
    if !result.success {
        return Err(io::Error::other(match &result.extraction.resolution {
            ResolutionOutcome::Failed { error } => error.as_str(),
            _ if result.cancelled => "Sync cancelled",
            _ => "Sync failed",
        }.to_owned()));
    }
    let added = result.added.len(); let modified = result.modified.len(); let removed = result.removed.len();
    let changes = added + modified + removed;
    if changes == 0 {
        writeln!(out, "{} Already up to date", g.info)?;
    } else {
        writeln!(out, "{} Synced {} changed files", g.ok, format_number(changes))?;
        let mut details = Vec::new();
        if added > 0 { details.push(format!("Added: {added}")); }
        if modified > 0 { details.push(format!("Modified: {modified}")); }
        if removed > 0 { details.push(format!("Removed: {removed}")); }
        writeln!(out, "{} {} {} {} nodes in {}", g.info, details.join(", "), g.dash,
            format_number(result.extraction.nodes_created), format_duration(result.extraction.timings.total_ms.max(0.0) as u64))?;
    }
    writeln!(out, "Done")
}
