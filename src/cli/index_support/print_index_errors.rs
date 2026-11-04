//! Ordered error-code counts and the result's conditional detail footers.

use super::format_number as number;
use crate::cli::Glyphs;
use crate::shared::Severity;
use crate::sync::IndexResult;
use std::io::{self, Write};

/// Prints the breakdown when files failed, or only the project detail hint when salvage warrants it.
pub(super) fn print_index_errors(r: &IndexResult, project: bool, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    if r.files_errored == 0 {
        if project && r.errors.iter().any(|e| e.code.as_deref() == Some("salvaged_stripped")) {
            writeln!(out, "{} See .codegraph/errors.log for details", g.info)?;
        }
        return Ok(());
    }
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for e in r.errors.iter().filter(|e| e.severity == Severity::Error) {
        let code = e.code.as_deref().filter(|s| !s.is_empty()).unwrap_or("unknown");
        if let Some((_, n)) = counts.iter_mut().find(|(c, _)| *c == code) { *n += 1; }
        else { counts.push((code, 1)); }
    }
    writeln!(out, "Error breakdown")?;
    for (code, count) in counts {
        writeln!(out, "{} {}", number(count), error_label(code))?;
    }
    if project { writeln!(out, "{} See .codegraph/errors.log for details", g.info)?; }
    if r.files_indexed > 0 {
        writeln!(out, "{} The index is fully usable {} only the failed files are missing.", g.info, g.dash)?;
    }
    Ok(())
}

fn error_label(code: &str) -> &str {
    match code {
        "parse_error" => "files failed to parse", "read_error" => "files could not be read",
        "size_exceeded" => "files exceeded size limit", "path_traversal" => "blocked paths",
        "unsupported_language" => "unsupported language", "parser_error" => "parser initialization failures",
        _ => code,
    }
}
