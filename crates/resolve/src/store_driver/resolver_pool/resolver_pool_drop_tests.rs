use super::pool_message::{FromWorker, ToWorker};
use super::pool_test_support::{output, reference};
use super::worker_inbox::WorkerInbox;
use super::ResolverPool;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};

mod integration {
    use super::*;

    #[test]
    fn zit_dropping_a_pool_after_a_batch_ends_and_joins_every_worker_inside_the_scope() {
        std::thread::scope(|scope| {
            let exits = Arc::new(AtomicUsize::new(0));
            let body = {
                let exits = exits.clone();
                move |worker, inbox: WorkerInbox, out: mpsc::Sender<FromWorker>| {
                    out.send(FromWorker::Ready { worker }).unwrap();
                    while let Ok(msg) = inbox.recv() {
                        if let ToWorker::Chunk { batch, index, refs } = msg {
                            out.send(FromWorker::Done {
                                batch,
                                index,
                                out: output(&refs),
                            })
                            .unwrap();
                        }
                    }
                    exits.fetch_add(1, Ordering::SeqCst);
                }
            };
            let pool = ResolverPool::start_with(scope, 3, body).unwrap();
            let chunks = (0..5).map(|n| vec![reference(&format!("r{n}"))]).collect();
            assert!(pool.resolve_batch(chunks, &mut |_| {}).is_ok());
            assert_eq!(
                exits.load(Ordering::SeqCst),
                0,
                "workers wait while the pool lives"
            );
            drop(pool);
            assert_eq!(exits.load(Ordering::SeqCst), 3);
        });
    }

    #[test]
    fn zit_dropping_a_pool_whose_worker_panicked_does_not_panic_the_scope() {
        let exits = Arc::new(AtomicUsize::new(0));
        std::thread::scope(|scope| {
            let body = {
                let exits = exits.clone();
                move |worker, inbox: WorkerInbox, out: mpsc::Sender<FromWorker>| {
                    out.send(FromWorker::Ready { worker }).unwrap();
                    if worker == 0 && inbox.recv().is_ok() {
                        panic!("worker panic");
                    }
                    while inbox.recv().is_ok() {}
                    exits.fetch_add(1, Ordering::SeqCst);
                }
            };
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            pool.forget_supertypes(&["type".into()]);
            // Closing drops forgets not yet taken, so wait for worker 0's panic before the drop closes the queue.
            assert!(matches!(
                pool.outbox.recv(),
                Ok(FromWorker::Exited { worker: 0 })
            ));
            drop(pool);
        });
        assert_eq!(exits.load(Ordering::SeqCst), 1);
    }
}
