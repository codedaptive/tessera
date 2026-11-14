//! `handle_orphans`: one `codegraph_orphans` call on an opened project (fork index.ts `orphansToolHandler`).

use super::read_orphans_args;
use crate::io::{search_project, OrphansIoOver};
use crate::orphans::{run_orphans, OrphansIo};
use crate::store::orphans_store_over;
use ::repo_state::WorktreeIndexMismatch;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::tool_support::handlers::tool_failure;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};
use vcs::{GitVcs, Revision};

/// Port of extension.ts `orphansTool.handle` and index.ts `orphansToolHandler`: inputs of the wrong type and every
/// check `run_orphans` answers with guidance (no base, unknown ref, no merge base, stale index, a search that cannot
/// run) are success-shaped text, never an error (the fork's "errors teach abandonment"); only a failed store read is
/// a tool failure. The pre-image is read from git at the merge base, the sources from the project's files, the
/// mentions through the indexed-text search. The worktree notice is the caller's (`_mismatch` is unread).
pub fn handle_orphans(
    project: &IndexedProject,
    args: &Map<String, Value>,
    _mismatch: Option<&WorktreeIndexMismatch>,
) -> ToolResult {
    let orphans_args = match read_orphans_args(args) {
        Ok(orphans_args) => orphans_args,
        Err(guidance) => return ToolResult::text(guidance),
    };
    let store = project.graph().store();
    let vcs = GitVcs::default();
    let search = |pattern: &str, max_hits: usize| search_project(project, pattern, max_hits);
    let io = |merge_base: &Revision| -> Box<dyn OrphansIo + '_> {
        Box::new(OrphansIoOver { vcs: &vcs, root: project.root(), merge_base: merge_base.clone(), search: &search })
    };
    match run_orphans(&vcs, &orphans_store_over(store), store, &io, project.root(), &orphans_args) {
        Ok(text) => ToolResult::text(text),
        Err(error) => tool_failure(&error.to_string()),
    }
}
