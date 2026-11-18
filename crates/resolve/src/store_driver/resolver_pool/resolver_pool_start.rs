//! `ResolverPool::start`: start a pool of store workers.

use std::path::Path;
use std::thread::Scope;

use super::store_worker::store_worker;
use super::ResolverPool;

impl<'scope> ResolverPool<'scope> {
    /// A pool of `min(workers, 16)` `store_worker`s, each reading the index at `db` for the project at `root`, its
    /// threads in `scope`. `None` below 2 workers, or when any worker's reader cannot open (a missing `db`, say);
    /// every thread started is joined before `None` returns (`start_with`).
    pub(crate) fn start<'env>(
        scope: &'scope Scope<'scope, 'env>,
        db: &Path,
        root: &Path,
        workers: usize,
    ) -> Option<Self> {
        let (db, root) = (db.to_path_buf(), root.to_path_buf());
        Self::start_with(scope, workers, move |worker, inbox, outbox| {
            store_worker(worker, &db, &root, inbox, outbox)
        })
    }
}
