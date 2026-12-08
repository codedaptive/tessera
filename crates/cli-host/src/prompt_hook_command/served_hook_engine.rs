//! `ServedHookEngine`: the real `HookEngine`, over the rebuild lock and the machine server's open-project table.

use std::any::Any;
use std::path::Path;
use std::sync::Arc;

use ::host_lock::writer::is_rebuild_in_progress;
use ::server_core::projects::OpenProjects;
use ::tool_support::project::IndexedProject;

use super::hook_engine::HookEngine;
use super::hook_index::HookIndex;
use super::indexed_hook_index::IndexedHookIndex;

/// Answers from `rebuild.pid` (`is_rebuild_in_progress`) and opens the project at a root through the server's
/// open-project table, so the hook reads the same open index every other call of the server reads, and never opens
/// one itself. A root the table cannot open, or holds as another kind of project, is no index.
pub(super) struct ServedHookEngine<'a> {
    pub(super) projects: &'a OpenProjects,
}

impl HookEngine for ServedHookEngine<'_> {
    fn rebuild_in_progress(&self, root: &Path) -> bool {
        is_rebuild_in_progress(root)
    }

    fn open(&self, root: &Path) -> Option<Box<dyn HookIndex>> {
        let handle: Arc<dyn Any + Send + Sync> = self.projects.open(root).ok()?;
        let project = Arc::downcast::<IndexedProject>(handle).ok()?;
        Some(Box::new(IndexedHookIndex { project }))
    }
}
