//! Error diagnostics shared by navigation commands.

use ::cli_support::Glyphs;
use std::io::Write;

/// Writes a glyph-prefixed error and returns the failing command status.
pub(crate) fn nav_error(glyphs: &Glyphs, err: &mut dyn Write, message: &str) -> i32 {
    let _ = writeln!(err, "{} {message}", glyphs.err);
    1
}
