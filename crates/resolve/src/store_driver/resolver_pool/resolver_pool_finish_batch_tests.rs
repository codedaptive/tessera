use super::pool_message::{FromWorker, ToWorker};
use super::pool_test_support::{output, reference};
use super::worker_inbox::WorkerInbox;
use std::sync::mpsc;

mod integration {
    use super::super::ResolverPool;
    use super::*;

    #[test]
    fn zit_finish_delivers_ticks_already_sent_before_it_starts() {
        std::thread::scope(|scope| {
            let (sent, received) = mpsc::channel();
            let body = move |worker, inbox: WorkerInbox, out: mpsc::Sender<FromWorker>| {
                out.send(FromWorker::Ready { worker }).unwrap();
                while let Ok(msg) = inbox.recv() {
                    if let ToWorker::Chunk { batch, index, refs } = msg {
                        out.send(FromWorker::Tick {
                            worker,
                            batch,
                            resolved: 1,
                        })
                        .unwrap();
                        out.send(FromWorker::Tick {
                            worker,
                            batch,
                            resolved: 2,
                        })
                        .unwrap();
                        out.send(FromWorker::Done {
                            batch,
                            index,
                            out: output(&refs),
                        })
                        .unwrap();
                        sent.send(()).unwrap();
                    }
                }
            };
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            let refs = vec![reference("one"), reference("two"), reference("three")];
            let batch = pool.begin_batch(vec![refs.clone()]).unwrap();
            received.recv().unwrap();
            let mut ticks = Vec::new();
            let result = pool.finish_batch(batch, &mut |n| ticks.push(n)).unwrap();
            assert_eq!(result, output(&refs));
            assert_eq!(ticks, [1, 3]);
        });
    }

    #[test]
    fn zit_finish_reports_worker_failure_and_poisons_later_begin() {
        std::thread::scope(|scope| {
            let body = |worker, inbox: WorkerInbox, out: mpsc::Sender<FromWorker>| {
                out.send(FromWorker::Ready { worker }).unwrap();
                while let Ok(msg) = inbox.recv() {
                    if let ToWorker::Chunk { batch, index, .. } = msg {
                        out.send(FromWorker::Failed {
                            worker,
                            batch,
                            index,
                            reason: "broken".into(),
                        })
                        .unwrap();
                    }
                }
            };
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            let batch = pool.begin_batch(vec![vec![reference("failure")]]).unwrap();
            assert!(pool.finish_batch(batch, &mut |_| {}).is_err());
            assert!(pool.begin_batch(vec![vec![reference("later")]]).is_err());
        });
    }
}
