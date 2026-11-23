//! `IndexedHookIndex`: the real `HookIndex`, an `IndexedProject` read by its symbol lookup, its segment matches and the explore tool.

use std::path::Path;

use ::graph::graph::symbol_lookup::SymbolLookupHost;
use ::repo_state::{detect_worktree_index_mismatch, worktree_mismatch_notice, GitVcs};
use ::server_core::projects::ProjectHandle;
use ::tool_explore::handlers::explore::handle_explore;
use ::tool_support::{folder::{is_partial_folder, PARTIAL_INDEX_SIGN}, text::trim_js_whitespace};
use ::tool_support::project::{IndexedProject, SegmentMatch};
use serde_json::{Map, Value};

use super::heal_segment_vocab_under_lock::heal_segment_vocab_under_lock;
use super::hook_answer::HookAnswer;
use super::hook_index::HookIndex;
use super::take_index_lock::take_index_lock;

/// The most segment matches the hook lists: the fork's `getSegmentMatches` default (`index.ts` :2693 at
/// `4fdda779`), which its hook relies on, so a prose prompt injects a short list rather than every related name.
const SEGMENT_MATCH_LIMIT: usize = 6;

/// An open project. Its explore answer carries the worktree notice the server's tool call adds (the fork's
/// `withWorktreeNotice`), which `handle_explore` itself does not write, and, when the answer is neither an error nor
/// blank and the project root is a partial folder, `PARTIAL_INDEX_SIGN` and a blank line in front of it all: the hook
/// caps its injection by cutting the end (`cap_prompt_hook_injection`), so a sign at the end of a long answer would
/// be lost.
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
            (Some(first), Some(m)) if !is_error => {
                format!("{}\n\n{}", worktree_mismatch_notice(m), first.text)
            }
            (Some(first), _) => first.text,
            (None, _) => String::new(),
        };
        // Blank as `front_load` judges it, so a blank answer stays blank and injects nothing.
        if is_error
            || trim_js_whitespace(&text).is_empty()
            || !is_partial_folder(self.project.root())
        {
            return HookAnswer { is_error, text };
        }
        HookAnswer {
            is_error,
            text: format!("{PARTIAL_INDEX_SIGN}\n\n{text}"),
        }
    }

    fn heal_segment_vocab(&self) -> bool {
        let store = self.project.graph().store();
        heal_segment_vocab_under_lock(
            || store.is_name_segment_vocab_empty(),
            || take_index_lock(self.project.root(), self.project.db_path()),
            || store.heal_segment_vocab_if_empty(),
        )
    }

    fn segment_matches(&self, words: &[String]) -> Vec<SegmentMatch> {
        // The hook stays silent rather than report a lookup failure.
        self.project
            .segment_matches(words, SEGMENT_MATCH_LIMIT)
            .unwrap_or_default()
    }

    fn close(self: Box<Self>) {
        // The hook has already answered; a store that fails to close has nothing to tell it.
        let _ = self.project.close();
    }
}
