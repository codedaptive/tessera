use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::thread::Scope;

use super::pool_message::{FromWorker, ToWorker};
use super::store_worker::store_worker;
use super::ResolverPool;

pub(crate) fn start_failing<'scope, 'env>(
    scope: &'scope Scope<'scope, 'env>, db: &Path, root: &Path, workers: usize,
    fail_at: usize, seen: Arc<AtomicUsize>,
) -> Option<ResolverPool<'scope>> {
    let db = db.to_path_buf();
    let root = root.to_path_buf();
    ResolverPool::start_with(scope, workers, move |worker, inbox, outbox| {
        let (send, receive) = mpsc::channel();
        let db = db.clone();
        let root = root.clone();
        let worker_outbox = outbox.clone();
        std::thread::scope(|scope| {
            scope.spawn(move || store_worker(worker, &db, &root, receive, worker_outbox));
            while let Ok(message) = inbox.recv() {
                if let ToWorker::Chunk { batch, index, .. } = &message {
                    if seen.fetch_add(1, Ordering::SeqCst) + 1 == fail_at {
                        let _ = outbox.send(FromWorker::Failed { worker, batch: *batch, index: *index, reason: "injected failure".into() });
                        continue;
                    }
                }
                if send.send(message).is_err() { break; }
            }
            drop(send);
        });
    })
}
