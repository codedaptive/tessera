//! `IndexEngine`: the real `HookEngine`, over the rebuild lock and the tools' indexed project.

use std::path::Path;

use ::host_lock::writer::is_rebuild_in_progress;
use ::tool_support::project::IndexedProject;

use super::hook_engine::HookEngine;
use super::hook_index::HookIndex;
use super::indexed_hook_index::IndexedHookIndex;

/// Answers from `rebuild.pid` (`is_rebuild_in_progress`) and opens with `IndexedProject::open`, which reads the
/// store without taking the builder's lock, so the open never repairs or blocks an index another process writes;
/// the one write the hook makes, the vocab heal, runs only under the index lock and never waits for it.
pub(super) struct IndexEngine;

impl HookEngine for IndexEngine {
    fn rebuild_in_progress(&self, root: &Path) -> bool {
        is_rebuild_in_progress(root)
    }

    fn open(&self, root: &Path) -> Option<Box<dyn HookIndex>> {
        let project = IndexedProject::open(root).ok()?;
        Some(Box::new(IndexedHookIndex { project }))
    }
}
