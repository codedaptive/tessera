//! Indexed-file warnings in the fork's fixed parse, partial, then salvage order.

use super::format_number as number;
use ::cli_support::Glyphs;
use ::shared::ExtractionError;
use ::shared::Severity;
use std::io::{self, Write};

/// Prints parse warnings, all partial messages, then a salvage count and first-three-entry path sample.
/// Entries retain input order within each group; only parse messages are severity-filtered, as in the fork.
pub(super) fn print_index_warnings(errors: &[ExtractionError], g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    let code_is = |e: &&ExtractionError, code: &str| e.code.as_deref() == Some(code);
    for warning in errors.iter().filter(|e| code_is(e, "parse_error") && e.severity == Severity::Warning) {
        writeln!(out, "{} {}", g.warn, warning.message)?;
    }
    for warning in errors.iter().filter(|e| code_is(e, "index_partial")) {
        writeln!(out, "{} {}", g.warn, warning.message)?;
    }
    let salvaged: Vec<_> = errors.iter().filter(|e| code_is(e, "salvaged_stripped")).collect();
    if !salvaged.is_empty() {
        let sample = salvaged.iter().take(3).filter_map(|e| e.file_path.as_deref()).collect::<Vec<_>>().join(", ");
        let more = if salvaged.len() > 3 { ", ..." } else { "" };
        writeln!(out, "{} {} file(s) indexed from comment-stripped source after repeated parse failures {} symbols may be incomplete ({sample}{more})",
            g.warn, number(salvaged.len()), g.dash)?;
    }
    Ok(())
}
