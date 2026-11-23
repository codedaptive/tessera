use super::pool_message::FromWorker;
use super::worker_inbox::WorkerInbox;
use super::ResolverPool;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};

mod integration {
    use super::*;

    #[test]
    fn zit_start_rejects_small_pools_caps_workers_and_drop_joins() {
        std::thread::scope(|scope| {
            let exits = Arc::new(AtomicUsize::new(0));
            let body = {
                let exits = exits.clone();
                move |worker, inbox: WorkerInbox, out: mpsc::Sender<FromWorker>| {
                    out.send(FromWorker::Ready { worker }).unwrap();
                    while inbox.recv().is_ok() {}
                    exits.fetch_add(1, Ordering::SeqCst);
                }
            };
            assert!(ResolverPool::start_with(scope, 0, body.clone()).is_none());
            assert!(ResolverPool::start_with(scope, 1, body.clone()).is_none());
            let pool = ResolverPool::start_with(scope, 9, body).unwrap();
            assert_eq!(pool.workers(), 9);
            drop(pool);
            assert_eq!(exits.load(Ordering::SeqCst), 9);
        });
    }

    #[test]
    fn zit_failed_open_joins_every_spawned_worker_before_returning_none() {
        std::thread::scope(|scope| {
            let exits = Arc::new(AtomicUsize::new(0));
            let body = {
                let exits = exits.clone();
                move |worker, inbox: WorkerInbox, out: mpsc::Sender<FromWorker>| {
                    if worker == 0 {
                        out.send(FromWorker::OpenFailed {
                            worker,
                            reason: "cannot open".into(),
                        })
                        .unwrap();
                    } else {
                        let _ = out.send(FromWorker::Ready { worker });
                        while inbox.recv().is_ok() {}
                    }
                    exits.fetch_add(1, Ordering::SeqCst);
                }
            };
            assert!(ResolverPool::start_with(scope, 4, body).is_none());
            assert_eq!(exits.load(Ordering::SeqCst), 4);
        });
    }
}
