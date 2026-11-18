use super::pool_message::{FromWorker, ToWorker};
use super::ResolverPool;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};

#[test]
fn start_rejects_small_pools_caps_workers_and_drop_joins() {
    std::thread::scope(|scope| {
        let exits = Arc::new(AtomicUsize::new(0));
        let body = { let exits = exits.clone(); move |worker, inbox: mpsc::Receiver<ToWorker>, out: mpsc::Sender<FromWorker>| {
            out.send(FromWorker::Ready { worker }).unwrap();
            while inbox.recv().is_ok() {}
            exits.fetch_add(1, Ordering::SeqCst);
        }};
        assert!(ResolverPool::start_with(scope, 0, body.clone()).is_none());
        assert!(ResolverPool::start_with(scope, 1, body.clone()).is_none());
        let pool = ResolverPool::start_with(scope, 9, body).unwrap();
        assert_eq!(pool.workers(), 4);
        drop(pool);
        assert_eq!(exits.load(Ordering::SeqCst), 4);
    });
}

#[test]
fn failed_open_joins_every_spawned_worker_before_returning_none() {
    std::thread::scope(|scope| {
        let exits = Arc::new(AtomicUsize::new(0));
        let body = { let exits = exits.clone(); move |worker, inbox: mpsc::Receiver<ToWorker>, out: mpsc::Sender<FromWorker>| {
            if worker == 0 {
                out.send(FromWorker::OpenFailed { worker, reason: "cannot open".into() }).unwrap();
            } else {
                let _ = out.send(FromWorker::Ready { worker });
                while inbox.recv().is_ok() {}
            }
            exits.fetch_add(1, Ordering::SeqCst);
        }};
        assert!(ResolverPool::start_with(scope, 4, body).is_none());
        assert_eq!(exits.load(Ordering::SeqCst), 4);
    });
}
