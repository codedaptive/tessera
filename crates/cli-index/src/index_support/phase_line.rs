//! The fork's plain phase lines for a build's progress.

use ::index::{IndexPhase, IndexProgress};
use std::io::{self, Write};

/// Prints the phase's line (`Scanning files...`, `Parsing code...`, `Resolving refs...`), as the fork's plain
/// progress does, when `p` reports a phase other than `last`, and records that phase in `last`.
pub(crate) fn phase_line(last: &mut Option<IndexPhase>, p: &IndexProgress, out: &mut dyn Write) -> io::Result<()> {
    let line = match p.phase {
        IndexPhase::Scanning => "Scanning files...",
        IndexPhase::Parsing => "Parsing code...",
        // Tessera reports Storing on each batch flush, between Parsing reports; the fork's cold build reports no
        // storing phase. So Storing prints nothing and leaves `last` as it was: Parsing is not repeated after it.
        IndexPhase::Storing => return Ok(()),
        IndexPhase::Resolving => "Resolving refs...",
    };
    if *last == Some(p.phase) {
        return Ok(());
    }
    *last = Some(p.phase);
    writeln!(out, "{line}")
}
