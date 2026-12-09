//! `OpenProjects::open_in`.

use super::open_projects_folder_key::folder_key;
use super::{OpenProject, OpenProjects, ProjectHandle};
use ::shared::git::canonical_with_missing_tail;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

/// The answer to an open once `close_all` has run.
const SHUTTING_DOWN: &str = "The server is shutting down.";

impl OpenProjects {
    /// The project at `root` (any spelling) from the data folder a request names (`folder`, its raw
    /// `CODEGRAPH_DIR`; None when unset), opened now if the table does not hold it, and marked used now. Rows are
    /// keyed by canonical root and `folder_key`: the server's own folder opens with the table's opener, another
    /// folder with its opener for other folders (`with_opener_in`), refused when it has none. Opens run under the
    /// table's lock, so two sessions racing on a first call never open one project twice. With an open hook
    /// (`with_open_hook`), a root the table does not hold in the server's own folder is first told to the hook
    /// with the lock let go, then the lock is taken again and the table read again: a session that opened the
    /// root meanwhile is used. `Err` is the opener's message, the refusal, or the shutdown text once `close_all`
    /// has run.
    pub fn open_in(
        &self,
        root: &Path,
        folder: Option<&str>,
    ) -> Result<Arc<dyn ProjectHandle>, String> {
        let root = canonical_with_missing_tail(root);
        let key = folder_key(&root, folder);
        let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        if table.closed {
            return Err(SHUTTING_DOWN.to_string());
        }
        if let (Some(hook), None) = (&self.open_hook, &key) {
            if !table.rows.iter().any(|r| r.root == root && r.folder.is_none()) {
                drop(table);
                hook(&root);
                table = self.table.lock().unwrap_or_else(|e| e.into_inner());
                if table.closed {
                    return Err(SHUTTING_DOWN.to_string());
                }
            }
        }
        let row = match table.rows.iter().position(|r| r.root == root && r.folder == key) {
            Some(i) => table.rows.remove(i),
            None => OpenProject {
                handle: self.open_new(&root, key.as_deref())?,
                root,
                folder: key,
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

    /// A new handle on the project at the canonical `root` from the folder `key` names (None: the server's own).
    fn open_new(&self, root: &Path, key: Option<&str>) -> Result<Arc<dyn ProjectHandle>, String> {
        match (key, &self.opener_in) {
            (None, _) => (self.opener)(root),
            (Some(name), Some(opener_in)) => opener_in(root, name),
            (Some(name), None) => Err(format!(
                "This server cannot open an index in the folder {name}."
            )),
        }
    }
}
