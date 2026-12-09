//! `OpenProjects::release_in`.

use super::open_projects_folder_key::folder_key;
use super::OpenProjects;
use ::shared::git::canonical_with_missing_tail;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

/// How often a release looks again whether the calls still using the project have finished. Short against a
/// tool call; the release only waits while one is running.
const IN_USE_POLL: Duration = Duration::from_millis(5);

impl OpenProjects {
    /// Lets go of the project at `root` (any spelling) in the data folder a request names (`folder`, its raw
    /// `CODEGRAPH_DIR`, keyed as `open_in` keys it), whether or not it is idle; the root's rows in other folders
    /// stay. The row leaves the table at once, so a call that names it meanwhile opens it again with a handle of
    /// its own, and this returns once the calls still using the released handle have finished, it has closed,
    /// and the release hook has been told the root and folder key. The hook is told even when the table did not
    /// hold the row. True when the table held it. The server's `codegraph/releaseProject` answers only after this
    /// returns, so a client that wants the project closed (the CLI before it rebuilds an index) knows the server
    /// no longer holds it.
    pub fn release_in(&self, root: &Path, folder: Option<&str>) -> bool {
        let root = canonical_with_missing_tail(root);
        let key = folder_key(&root, folder);
        let released = {
            let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
            let row = table.rows.iter().position(|r| r.root == root && r.folder == key);
            let row = row.map(|i| table.rows.remove(i));
            self.changed.notify_all();
            row
        };
        let held = released.is_some();
        if let Some(row) = released {
            while Arc::strong_count(&row.handle) > 1 {
                std::thread::sleep(IN_USE_POLL);
            }
            drop(row);
        }
        self.tell_released(&[(root, key)]);
        held
    }
}
