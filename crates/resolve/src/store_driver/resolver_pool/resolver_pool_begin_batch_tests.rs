use super::pool_message::{FromWorker, ToWorker};
use super::pool_test_support::{output, reference, ticking_worker};
use super::ResolverPool;
use std::sync::{mpsc, Arc, Mutex};

mod integration {
    use super::*;

    #[test]
    fn zit_begin_finish_merges_seven_chunks_in_index_order_like_resolve_batch() {
        std::thread::scope(|scope| {
            let (release, wait) = mpsc::channel::<()>();
            let wait = Arc::new(Mutex::new(wait));
            let body = move |worker, inbox: mpsc::Receiver<ToWorker>, out: mpsc::Sender<FromWorker>| {
                out.send(FromWorker::Ready { worker }).unwrap();
                while let Ok(msg) = inbox.recv() {
                    if let ToWorker::Chunk { batch, index, refs } = msg {
                        if index == 0 {
                            wait.lock().unwrap().recv().unwrap();
                        }
                        out.send(FromWorker::Tick { worker, batch, resolved: refs.len() }).unwrap();
                        out.send(FromWorker::Done { worker, batch, index, out: output(&refs) }).unwrap();
                        if index == 1 {
                            release.send(()).unwrap();
                        }
                    }
                }
            };
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            let refs: Vec<_> = ["one", "two", "three", "four", "five", "six", "seven"]
                .iter().map(|name| reference(name)).collect();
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
            let pool = ResolverPool::start_with(scope, 2, ticking_worker).unwrap();
            let a: Vec<_> = (0..40).map(|i| reference(&format!("a{i}"))).collect();
            let b: Vec<_> = (0..100).map(|i| reference(&format!("b{i}"))).collect();
            let first = pool.begin_batch(a.iter().cloned().map(|r| vec![r]).collect()).unwrap();
            let second = pool.begin_batch(vec![b.clone()]).unwrap();
            let mut first_ticks = Vec::new();
            let first_result = pool.finish_batch(first, &mut |n| {
                assert!(n <= 40, "first batch reported progress from the second batch: {n}");
                first_ticks.push(n);
            }).unwrap();
            assert_eq!(first_result, output(&a));
            assert_eq!(first_ticks, (1..=40).collect::<Vec<_>>());
            let mut second_ticks = Vec::new();
            let second_result = pool.finish_batch(second, &mut |n| second_ticks.push(n)).unwrap();
            assert_eq!(second_result, output(&b));
            assert_eq!(second_ticks, (1..=100).collect::<Vec<_>>());
        });
    }

    #[test]
    fn zit_begin_batch_rejects_a_previously_failed_pool() {
        std::thread::scope(|scope| {
            let body = |worker, inbox: mpsc::Receiver<ToWorker>, out: mpsc::Sender<FromWorker>| {
                out.send(FromWorker::Ready { worker }).unwrap();
                while let Ok(msg) = inbox.recv() {
                    if let ToWorker::Chunk { batch, index, .. } = msg {
                        out.send(FromWorker::Failed { worker, batch, index, reason: "broken".into() }).unwrap();
                    }
                }
            };
            let pool = ResolverPool::start_with(scope, 2, body).unwrap();
            assert!(pool.resolve_batch(vec![vec![reference("failure")]], &mut |_| {}).is_err());
            assert!(pool.begin_batch(vec![vec![reference("later")]]).is_err());
        });
    }
}
