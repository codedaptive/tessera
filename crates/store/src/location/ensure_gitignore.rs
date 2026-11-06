//! `ensure_gitignore`: create or upgrade the fork's generated wildcard ignore file.

use std::path::Path;

// The wildcard policy is shared by the two tools' side-by-side data files (R-2).
const GITIGNORE_CONTENT: &str =
    "# CodeGraph data files — local to each machine, not for committing.\n\
# Ignore everything in .codegraph/ except this file itself, so transient\n\
# files (the database, daemon.pid, sockets, logs) never show up in git.\n\
*\n!.gitignore\n";
const GITIGNORE_MARKER: &str = "# CodeGraph data files";

fn js_whitespace(character: char) -> bool {
    // ECMAScript trim includes the BOM and excludes NEXT LINE, unlike Rust's Unicode trim.
    character == '\u{feff}' || (character.is_whitespace() && character != '\u{0085}')
}

/// Best-effort: write an absent/unreadable file or a generated default without a bare wildcard.
/// Leave other readable contents unchanged; false means a needed write failed.
pub(super) fn ensure_gitignore(path: &Path) -> bool {
    if let Ok(bytes) = std::fs::read(path) {
        // Node's UTF-8 read is lossy; invalid bytes do not make a user file absent or unreadable.
        let existing = String::from_utf8_lossy(&bytes);
        let generated = existing
            .trim_start_matches(js_whitespace)
            .starts_with(GITIGNORE_MARKER);
        let wildcard = existing
            .split('\n')
            .any(|line| line.trim_matches(js_whitespace) == "*");
        if !generated || wildcard {
            return true;
        }
    }
    std::fs::write(path, GITIGNORE_CONTENT).is_ok()
}
