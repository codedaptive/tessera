//! `BuilderService`: the index builder's logic, apart from its process (the fork's `BuilderService` in
//! `src/extensions/host/builder/service.ts`, with its `HolderSet`).

use std::sync::Arc;
use std::thread::JoinHandle;

use super::service_shared::ServiceShared;

/// The builder in one process, so a test can run it in-process: the queue (`BuilderQueue` on the state dir), the
/// held roots, and the request handler a channel of JSON lines feeds (`serve`, or `handle` for one request).
///
/// Every index write is a job on the queue, run one at a time by the runner thread: cold builds, the writable open
/// of a held root, its catch-up, every sync (a caller's or a watcher's). A held root has its index open for writing,
/// `writer.pid` taken in mode `builder`, and a watcher whose change sets are queued as `watch-sync` jobs; another
/// live process owning `writer.pid` leaves the hold serving nothing until it is gone. A poll thread pushes each held
/// root's watcher state as `freshness` when it changes. Stopping (or dropping) the service releases every hold but
/// the one whose job is still running past the stop's grace (see `stop`).
pub struct BuilderService {
    pub(super) shared: Arc<ServiceShared>,
    /// The runner and the poll thread, joined by `stop` (the runner only when its job ended within the grace).
    pub(super) threads: Vec<JoinHandle<()>>,
}
