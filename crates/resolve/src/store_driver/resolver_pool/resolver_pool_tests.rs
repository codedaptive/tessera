use super::pool_message::{FromWorker, ToWorker};
use super::ResolverPool;
use std::sync::mpsc;

mod integration {
    use super::*;

    #[test]
    fn zit_the_pool_holds_no_outbox_sender_so_its_outbox_disconnects_once_every_worker_ends() {
        std::thread::scope(|scope| {
            let body = |worker, inbox: mpsc::Receiver<ToWorker>, out: mpsc::Sender<FromWorker>| {
                out.send(FromWorker::Ready { worker }).unwrap();
                while inbox.recv().is_ok() {}
            };
            let mut pool = ResolverPool::start_with(scope, 2, body).unwrap();
            assert!(!pool.failed.get());
            pool.inboxes.clear();
            let mut exited: Vec<usize> = (0..2)
                .map(|_| match pool.outbox.recv() {
                    Ok(FromWorker::Exited { worker }) => worker,
                    other => panic!("expected an exit, got {other:?}"),
                })
                .collect();
            exited.sort();
            assert_eq!(exited, [0, 1]);
            assert!(pool.outbox.recv().is_err());
        });
    }
}
