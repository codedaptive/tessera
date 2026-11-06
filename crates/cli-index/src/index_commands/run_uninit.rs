//! Remove one initialized project and its owned git sync-hook blocks.

use crate::index_support::IndexOptions;
use ::cli_support::Glyphs;
use ::store::location::is_initialized;
use ::store::location::remove_directory;
use ::index::remove_git_sync_hook;
use ::repo_state::SystemGit;
use ::index::DEFAULT_SYNC_HOOKS;
use std::io::{self, BufRead, Write};
use std::path::Path;

/// The fork's uninit confirmation: only an exact case-insensitive `y` consents; EOF cancels.
/// An uninitialized path and cancelled confirmation are successful no-ops. Owner removal never follows
/// a data-directory symlink to delete its target. Hook cleanup preserves unrelated user content.
pub(crate) fn run_uninit(
    root: &Path, options: &IndexOptions, g: &Glyphs,
    input: &mut dyn BufRead, out: &mut dyn Write,
) -> io::Result<i32> {
    if !is_initialized(root) {
        writeln!(out, "{} CodeGraph is not initialized in {}", g.warn, root.display())?;
        return Ok(0);
    }
    if !options.force {
        write!(out, "{} This will permanently delete all CodeGraph data. Continue? (y/N) ", g.warn)?;
        out.flush()?;
        let mut answer = String::new(); input.read_line(&mut answer)?;
        if !answer.trim_end_matches(['\r', '\n']).eq_ignore_ascii_case("y") {
            writeln!(out, "{} Cancelled", g.info)?;
            return Ok(0);
        }
    }
    remove_directory(root)?;
    let removed = remove_git_sync_hook(&SystemGit, root, &DEFAULT_SYNC_HOOKS);
    if !removed.installed.is_empty() {
        let names = removed.installed.iter().map(|h| h.as_str()).collect::<Vec<_>>().join(", ");
        let plural = if removed.installed.len() > 1 { "s" } else { "" };
        writeln!(out, "{} Removed git {names} sync hook{plural}", g.info)?;
    }
    writeln!(out, "{} Removed CodeGraph from {}", g.ok, root.display())?;
    Ok(0)
}
