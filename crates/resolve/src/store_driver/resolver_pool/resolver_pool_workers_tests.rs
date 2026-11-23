use super::pool_message::FromWorker;
use super::worker_inbox::WorkerInbox;
use super::ResolverPool;
use std::sync::mpsc;

mod integration {
    use super::*;

    #[test]
    fn zit_workers_is_the_number_asked_for_up_to_sixteen() {
        let body = |worker, inbox: WorkerInbox, out: mpsc::Sender<FromWorker>| {
            out.send(FromWorker::Ready { worker }).unwrap();
            while inbox.recv().is_ok() {}
        };
        std::thread::scope(|scope| {
            for (asked, runs) in [(2, 2), (4, 4), (5, 5), (16, 16), (17, 16)] {
                assert_eq!(
                    ResolverPool::start_with(scope, asked, body)
                        .unwrap()
                        .workers(),
                    runs
                );
            }
        });
    }
}
