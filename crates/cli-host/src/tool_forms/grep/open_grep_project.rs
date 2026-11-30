//! `open_grep_project`: the index `<program> grep` searches (fork grep-command.ts `runGrepCommand`, root and open).

use ::server_core::anchor::nearest_index_root;
use ::shared::git::resolve_path;
use ::shared::PROGRAM_NAME;
use ::store::location::is_initialized;
use ::tool_support::project::IndexedProject;
use std::path::Path;

/// Opens `project_path` resolved against `cwd` when given (no upward walk), else the nearest index at or above
/// `cwd`. The error is the whole stderr line without its newline: no index above `cwd`, no index at the given
/// root, or the open's own message after `✗`.
pub(crate) fn open_grep_project(project_path: Option<&str>, cwd: &Path) -> Result<IndexedProject, String> {
    let root = match project_path {
        Some(path) => resolve_path(cwd, Path::new(path)),
        None => nearest_index_root(cwd).ok_or_else(|| {
            format!(
                "✗ no codegraph index at or above {} — run {PROGRAM_NAME} init in the project first",
                cwd.display()
            )
        })?,
    };
    if !is_initialized(&root) {
        return Err(format!("✗ no codegraph index at {} — run {PROGRAM_NAME} init there first", root.display()));
    }
    IndexedProject::open(&root).map_err(|message| format!("✗ {message}"))
}
