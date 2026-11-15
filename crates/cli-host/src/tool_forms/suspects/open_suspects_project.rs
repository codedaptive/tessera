//! `open_suspects_project`: the index `tessera suspects` reads (fork resolution/extension.ts
//! `registerSuspectsCommand`, root lookup and open).

use ::server_core::anchor::nearest_index_root;
use ::shared::git::resolve_path;
use ::shared::PROGRAM_NAME;
use ::tool_support::project::IndexedProject;
use std::path::Path;

/// Opens the nearest index at or above `path` resolved against `cwd` (default `cwd`). The error is the whole
/// stderr line without its newline: no index at or above that start, or the open's message after
/// `✗ suspects failed:` (an index that exists but cannot be read).
pub(crate) fn open_suspects_project(path: Option<&str>, cwd: &Path) -> Result<IndexedProject, String> {
    let start = resolve_path(cwd, Path::new(path.unwrap_or(".")));
    let root = nearest_index_root(&start).ok_or_else(|| {
        format!(
            "✗ No CodeGraph index at or above {}. Run `{PROGRAM_NAME} init` in the project first.",
            start.display()
        )
    })?;
    IndexedProject::open(&root).map_err(|message| format!("✗ suspects failed: {message}"))
}
