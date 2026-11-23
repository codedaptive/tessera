use super::pool_message::{FromWorker, ToWorker};
use super::pool_test_support::{output, reference};
use super::worker_inbox::WorkerInbox;
use super::ResolverPool;
use std::sync::{mpsc, Arc, Mutex};

mod integration {
    use super::*;

    #[test]
    fn zit_begun_batch_completes_without_finish() {
        std::thread::scope(|scope| {
            let body = |worker, inbox: WorkerInbox, out: mpsc::Sender<FromWorker>| {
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
            };
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            pool.begin_batch(
                (0..9)
                    .map(|i| vec![reference(&format!("ref{i}"))])
                    .collect(),
            )
            .unwrap();
            let mut indexes = Vec::new();
            // This bound only stops a hang; it measures nothing.
            while let Ok(message) = pool.outbox.recv_timeout(std::time::Duration::from_secs(30)) {
                if let FromWorker::Done { index, .. } = message {
                    indexes.push(index);
                    if indexes.len() == 9 {
                        break;
                    }
                }
            }
            indexes.sort_unstable();
            assert_eq!(indexes, (0..9).collect::<Vec<_>>());
        });
    }

    #[test]
    fn zit_begin_finish_merges_seven_chunks_in_index_order_like_resolve_batch() {
        std::thread::scope(|scope| {
            let (release, wait) = mpsc::channel::<()>();
            let wait = Arc::new(Mutex::new(wait));
            let body = move |worker, inbox: WorkerInbox, out: mpsc::Sender<FromWorker>| {
                out.send(FromWorker::Ready { worker }).unwrap();
                while let Ok(msg) = inbox.recv() {
                    if let ToWorker::Chunk { batch, index, refs } = msg {
                        if index == 0 {
                            wait.lock().unwrap().recv().unwrap();
                        }
                        out.send(FromWorker::Tick {
                            worker,
                            batch,
                            resolved: refs.len(),
                        })
                        .unwrap();
                        out.send(FromWorker::Done {
                            batch,
                            index,
                            out: output(&refs),
                        })
                        .unwrap();
                        if index == 1 {
                            release.send(()).unwrap();
                        }
                    }
                }
            };
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            let refs: Vec<_> = ["one", "two", "three", "four", "five", "six", "seven"]
                .iter()
                .map(|name| reference(name))
                .collect();
            let chunks: Vec<_> = refs.iter().cloned().map(|r| vec![r]).collect();
            let batch = pool.begin_batch(chunks.clone()).unwrap();
            let result = pool.finish_batch(batch, &mut |_| {}).unwrap();
            assert_eq!(result, output(&refs));
            let baseline = pool.resolve_batch(chunks, &mut |_| {}).unwrap();
            assert_eq!(baseline, output(&refs));
            assert_eq!(result, baseline);
        });
    }

    #[test]
    fn zit_two_begun_batches_keep_outputs_and_ticks_separate() {
        std::thread::scope(|scope| {
            let (release, wait) = mpsc::channel::<()>();
            let wait = Arc::new(Mutex::new(wait));
            let body = move |worker, inbox: WorkerInbox, out: mpsc::Sender<FromWorker>| {
                out.send(FromWorker::Ready { worker }).unwrap();
                while let Ok(msg) = inbox.recv() {
                    if let ToWorker::Chunk { batch, index, refs } = msg {
                        if refs[0].reference_name == "a0" {
                            wait.lock().unwrap().recv().unwrap();
                        }
                        for _ in &refs {
                            out.send(FromWorker::Tick {
                                worker,
                                batch,
                                resolved: 1,
                            })
                            .unwrap();
                        }
                        out.send(FromWorker::Done {
                            batch,
                            index,
                            out: output(&refs),
                        })
                        .unwrap();
                        if refs[0].reference_name == "b0" {
                            release.send(()).unwrap();
                        }
                    }
                }
            };
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            let a = vec![reference("a0"), reference("a1")];
            let b = vec![reference("b0"), reference("b1")];
            let first = pool.begin_batch(vec![a.clone()]).unwrap();
            let second = pool
                .begin_batch(b.iter().cloned().map(|r| vec![r]).collect())
                .unwrap();
            let mut first_ticks = Vec::new();
            let first_result = pool
                .finish_batch(first, &mut |n| first_ticks.push(n))
                .unwrap();
            assert_eq!(first_result, output(&a));
            assert_eq!(first_ticks, [1, 2]);
            let mut second_ticks = Vec::new();
            let second_result = pool
                .finish_batch(second, &mut |n| second_ticks.push(n))
                .unwrap();
            assert_eq!(second_result, output(&b));
            assert_eq!(second_ticks, [1, 2]);
        });
    }

    #[test]
    fn zit_begin_batch_rejects_a_previously_failed_pool() {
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
            assert!(pool
                .resolve_batch(vec![vec![reference("failure")]], &mut |_| {})
                .is_err());
            assert!(pool.begin_batch(vec![vec![reference("later")]]).is_err());
        });
    }
}
