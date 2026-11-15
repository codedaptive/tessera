//! `IndexedHookIndex`: the real `HookIndex`, an `IndexedProject` read by the explore tool.

use std::path::Path;

use ::graph::graph::symbol_lookup::SymbolLookupHost;
use ::repo_state::{detect_worktree_index_mismatch, worktree_mismatch_notice, GitVcs};
use ::server_core::projects::ProjectHandle;
use ::tool_explore::handlers::explore::handle_explore;
use ::tool_support::project::IndexedProject;
use serde_json::{Map, Value};

use super::hook_answer::HookAnswer;
use super::hook_index::HookIndex;

/// An open project. Its explore answer carries the worktree notice the server's tool call adds (the fork's
/// `withWorktreeNotice`), which `handle_explore` itself does not write.
pub(super) struct IndexedHookIndex {
    pub(super) project: IndexedProject,
}

impl HookIndex for IndexedHookIndex {
    fn has_symbol(&self, name: &str) -> bool {
        !self.project.nodes_by_name(name).is_empty()
    }

    fn explore(&self, query: &str, cwd: &Path) -> HookAnswer {
        let mismatch = detect_worktree_index_mismatch(&GitVcs::default(), cwd, self.project.root());
        let args = Map::from_iter([("query".to_string(), Value::String(query.to_string()))]);
        let result = handle_explore(&self.project, &args, mismatch.as_ref());
        let is_error = result.is_error;
        let text = match (result.content.into_iter().next(), &mismatch) {
            (Some(first), Some(m)) if !is_error => format!("{}\n\n{}", worktree_mismatch_notice(m), first.text),
            (Some(first), _) => first.text,
            (None, _) => String::new(),
        };
        HookAnswer { is_error, text }
    }

    fn close(self: Box<Self>) {
        // The hook has already answered; a store that fails to close has nothing to tell it.
        let _ = self.project.close();
    }
}
