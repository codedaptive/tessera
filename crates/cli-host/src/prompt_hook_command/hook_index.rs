//! `HookIndex`: an index the hook opened, for the reads it makes (symbols, explore, segment matches) and one vocab heal.

use std::path::Path;

use ::tool_support::project::SegmentMatch;

use super::hook_answer::HookAnswer;

/// One open index. Its reads never write; only `heal_segment_vocab` may, through a writer of its own under the
/// index lock.
pub(super) trait HookIndex {
    /// Whether the index holds a node with exactly this name (the fork's `getNodesByName(name).length > 0`).
    fn has_symbol(&self, name: &str) -> bool;
    /// `codegraph_explore` with `{"query": query}`, for an agent working in `cwd`.
    fn explore(&self, query: &str, cwd: &Path) -> HookAnswer;
    /// Whether the segment vocabulary is usable (the fork's `healSegmentVocabIfEmpty`): true when it has rows
    /// already or was filled from the graph now, or when the read of whether it is empty fails; false, the fork's
    /// `noop-vocab-empty`, for an empty graph, an index lock another writer holds, or a failure to take the lock or
    /// to heal.
    fn heal_segment_vocab(&self) -> bool;
    /// The index's verified segment matches for the prose `words` (the fork's `getSegmentMatches`): at most 6, the
    /// fork's default limit; empty when the lookup fails.
    fn segment_matches(&self, words: &[String]) -> Vec<SegmentMatch>;
    /// Close the index; a failure to close changes nothing the hook does.
    fn close(self: Box<Self>);
}
