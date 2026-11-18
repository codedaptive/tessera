use super::pool_message::{FromWorker, ToWorker};
use super::ResolverPool;
use std::sync::mpsc;

#[test]
fn workers_is_the_number_asked_for_up_to_four() {
    let body = |worker, inbox: mpsc::Receiver<ToWorker>, out: mpsc::Sender<FromWorker>| {
        out.send(FromWorker::Ready { worker }).unwrap();
        while inbox.recv().is_ok() {}
    };
    std::thread::scope(|scope| {
        for (asked, runs) in [(2, 2), (3, 3), (4, 4), (5, 4), (16, 4)] {
            assert_eq!(ResolverPool::start_with(scope, asked, body).unwrap().workers(), runs);
        }
    });
}
