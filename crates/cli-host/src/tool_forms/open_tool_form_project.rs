//! `open_tool_form_project`: the index lookup the tool forms share, the index a form such as `tessera blast` reports
//! on (fork blast/extension.ts `registerBlastCommand`'s root choice, with queries/shared/nested-repo.ts
//! `isUncoveredNestedRepo`; the fork's orphans/extension.ts:29-36 resolves its project the same way).

use super::has_files_under::has_files_under;
use ::repo_state::{nested_repository_below, Vcs};
use ::server_core::anchor::nearest_index_root;
use ::shared::PROGRAM_NAME;
use ::tool_support::project::IndexedProject;
use std::path::Path;

/// Opens the nearest index at or above `start`. When `start` is in a git repository nested below that index's root
/// (`nested_repository_below`) and the index holds no file under it, `start` has no index of its own: the same
/// no-index error as when none is found. An index whose files cannot be read is no evidence the repository is left
/// out, so it counts as covering it. The error is the whole stderr line without its newline.
pub(crate) fn open_tool_form_project(vcs: &dyn Vcs, start: &Path) -> Result<IndexedProject, String> {
    let no_index = || format!("✗ no CodeGraph index at {} — run `{PROGRAM_NAME} init` first", start.display());
    let root = nearest_index_root(start).ok_or_else(no_index)?;
    let project = IndexedProject::open(&root).map_err(|message| format!("✗ {message}"))?;
    let uncovered = nested_repository_below(vcs, start, &root).is_some_and(|nested| {
        let files = project.graph().store().all_files();
        files.is_ok_and(|files| !has_files_under(&files, &nested.rel_path))
    });
    if uncovered {
        return Err(no_index());
    }
    Ok(project)
}
