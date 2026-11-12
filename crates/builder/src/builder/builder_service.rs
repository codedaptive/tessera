//! `BuilderService`: the index builder's logic, apart from its process (the fork's `BuilderService` in
//! `src/extensions/host/builder/service.ts`, with its `HolderSet`).

#[cfg(any(test, feature = "test-support"))]
use std::sync::OnceLock;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use super::service_shared::ServiceShared;

/// The builder in one process, so a test can run it in-process: the queue (`BuilderQueue` on the state dir), the
/// held roots, and the request handler a channel of JSON lines feeds (`serve`, or `handle` for one request).
///
/// Every index write is a job on the queue, run one at a time by the runner thread: cold builds, the writable open
/// of a held root, its catch-up, every sync (a caller's or a watcher's). A held root has its index open for writing,
/// `writer.pid` taken in mode `builder`, and a watcher whose change sets are queued as `watch-sync` jobs; another
/// live process owning `writer.pid` leaves the hold serving nothing until it is gone. A poll thread pushes each held
/// root's watcher state as `freshness` when it changes. Stopping (or dropping) the service starts bounded teardown
/// of non-busy holds; a hold with a job still running past the grace is left held (see `stop`).
pub struct BuilderService {
    pub(super) shared: Arc<ServiceShared>,
    /// The runner and the poll thread, joined off-thread by `stop` (the runner only if done within the grace).
    pub(super) threads: Mutex<Vec<JoinHandle<()>>>,
    /// The teardown thread the effective `stop` started, kept so a test can join it (`await_teardown`); it returns
    /// how many service threads it joined. Nothing joins it in production: dropping the service detaches it.
    pub(super) teardown: Mutex<Option<JoinHandle<usize>>>,
    /// The teardown's join count once `await_teardown` has joined it, so every later wait answers the same.
    #[cfg(any(test, feature = "test-support"))]
    pub(super) teardown_joined: OnceLock<usize>,
}
