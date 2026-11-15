//! `HookIndex`: an index the hook opened, for the reads it makes.

use std::path::Path;

use super::hook_answer::HookAnswer;

/// One open index, read-only.
pub(super) trait HookIndex {
    /// Whether the index holds a node with exactly this name (the fork's `getNodesByName(name).length > 0`).
    fn has_symbol(&self, name: &str) -> bool;
    /// `codegraph_explore` with `{"query": query}`, for an agent working in `cwd`.
    fn explore(&self, query: &str, cwd: &Path) -> HookAnswer;
    /// Close the index; a failure to close changes nothing the hook does.
    fn close(self: Box<Self>);
}
