//! `OpenProjects::open`.

use super::{OpenProject, OpenProjects, ProjectHandle};
use ::shared::git::canonical_with_missing_tail;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

impl OpenProjects {
    /// The project at `root` (any spelling: it is keyed by its canonical root), opened now if the table does
    /// not hold it, and marked used now. Opens run under the table's lock, so two sessions racing on a first
    /// call never open one project twice. `Err` is the opener's message, or the shutdown text once
    /// `close_all` has run.
    pub fn open(&self, root: &Path) -> Result<Arc<dyn ProjectHandle>, String> {
        let root = canonical_with_missing_tail(root);
        let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        if table.closed {
            return Err("The server is shutting down.".to_string());
        }
        let row = match table.rows.iter().position(|r| r.root == root) {
            Some(i) => table.rows.remove(i),
            None => OpenProject {
                handle: (self.opener)(&root)?,
                root,
                used_at: Instant::now(),
                pinned: false,
            },
        };
        let handle = row.handle.clone();
        // A use clears the recorded pin rather than keeping it: the row's next deadline then wakes the idle
        // closer, which asks the check again, so a root unpinned since it was last asked still closes on time.
        table.rows.push(OpenProject {
            used_at: Instant::now(),
            pinned: false,
            ..row
        });
        self.changed.notify_all();
        Ok(handle)
    }
}
