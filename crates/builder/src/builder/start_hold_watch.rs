//! `start_hold_watch`: the watcher of a held root.

use std::path::Path;
use std::sync::Arc;

use super::hold_key::HoldKey;
use super::queue_watch_sync::queue_watch_sync;
use super::service_shared::ServiceShared;
use ::store::Store;
use ::watcher::project_index::project_scan_config_in;
use ::watch_sync::SyncRunner;
use ::watcher::WatchStartError;
use ::watch_sync::WatchSync;

/// Starts a `WatchSync` on `root` with the service's watch options, whose runner queues each change set as a
/// `watch-sync` job of the hold `key` and waits for it (`queue_watch_sync`), never syncing itself: every write is a
/// job, in the queue's order. For a named folder (`key.folder`) the watcher's scan config is
/// `project_scan_config_in` with that name, built again each time the watcher asks (so scope edits are still read),
/// so it skips that index folder (SPEC rule 39); the default folder keeps the options' own. The unchanged-metadata guard reads `store`'s records (it is on where the options turn it on,
/// Windows by default). `None` when the watcher does not start: the policy turned watching off, or it failed; the
/// reason is logged, and the root is still held (syncs and catch-ups run, nothing follows edits).
pub(super) fn start_hold_watch(
    shared: &Arc<ServiceShared>,
    root: &Path,
    key: &HoldKey,
    generation: u64,
    store: &Arc<Store>,
) -> Option<WatchSync> {
    let mut options = (shared.options.watch_options)();
    if let Some(name) = key.folder.clone() {
        let root = root.to_path_buf();
        options.watch.scan_config = Some(Arc::new(move || project_scan_config_in(&root, &name)));
    }
    let records = store.clone();
    options.indexed_record = Some(Arc::new(move |rel: &str| records.file_by_path(rel).ok().flatten()));
    let weak = Arc::downgrade(shared);
    let owned_key = key.clone();
    let runner: SyncRunner = Box::new(move |changes, _scope| queue_watch_sync(&weak, &owned_key, generation, changes));
    let key = &key.root;
    match WatchSync::start(root, options, runner) {
        Ok(watch) => {
            shared.log(&format!("File watcher active for {key} — graph will auto-sync on changes"));
            Some(watch)
        }
        Err(WatchStartError::Disabled(reason)) => {
            shared.log(&format!("File watcher disabled for {key} — {reason}."));
            None
        }
        Err(WatchStartError::Degraded(reason) | WatchStartError::Failed(reason)) => {
            shared.log(&format!("File watcher could not start for {key}: {reason}"));
            None
        }
    }
}
