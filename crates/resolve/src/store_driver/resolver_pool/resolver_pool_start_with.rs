//! `ResolverPool::start_with`: start a pool around any worker body.

use std::cell::Cell;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::Scope;

use super::exit_guard::ExitGuard;
use super::pool_message::{FromWorker, ToWorker};
use super::ResolverPool;

/// The most workers a pool starts, as the fork's MAX_RESOLVE_WORKERS (resolver-pool.ts:85-93): the caller writes
/// every batch itself, in order, and that keeps about this many busy; a further worker mostly waits.
const MAX_RESOLVE_WORKERS: usize = 4;

impl<'scope> ResolverPool<'scope> {
    /// `None` below 2 workers, where the pool is not worth its start (the fork returns null below 2,
    /// resolver-pool.ts:188). Otherwise spawns `min(workers, 4)` threads in `scope`, each running `body(worker
    /// number, its inbox, the shared outbox)` under an `ExitGuard`, and reads their answers until the first that is
    /// not `Ready`: `Ready` from every one gives the pool; the first other answer (`OpenFailed`, or `Exited` from a
    /// body that ended first) stops the wait and drops the pool, which closes the inboxes and joins every thread
    /// spawned, and gives `None`. The guard makes every thread answer, so the wait needs no timeout.
    pub(crate) fn start_with<'env, B>(scope: &'scope Scope<'scope, 'env>, workers: usize, body: B) -> Option<Self>
    where
        B: Fn(usize, Receiver<ToWorker>, Sender<FromWorker>) + Send + Sync + Clone + 'scope,
    {
        if workers < 2 {
            return None;
        }
        let count = workers.min(MAX_RESOLVE_WORKERS);
        let (outbox_sender, outbox) = mpsc::channel();
        let mut pool = ResolverPool {
            inboxes: Vec::with_capacity(count),
            outbox,
            handles: Vec::with_capacity(count),
            failed: Cell::new(false),
        };
        for worker in 0..count {
            let (inbox_sender, inbox) = mpsc::channel();
            let outbox = outbox_sender.clone();
            let body = body.clone();
            pool.handles.push(scope.spawn(move || {
                let _exit = ExitGuard { worker, outbox: outbox.clone() };
                body(worker, inbox, outbox);
            }));
            pool.inboxes.push(inbox_sender);
        }
        drop(outbox_sender);
        (0..count)
            .all(|_| matches!(pool.outbox.recv(), Ok(FromWorker::Ready { .. })))
            .then_some(pool)
    }
}
