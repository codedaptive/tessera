use super::chunk_queue::ChunkQueue;
use super::chunk_runner::ChunkRunner;
use super::pool_message::FromWorker;
use super::pool_test_support::{chunks, inbox};
use super::pool_worker::serve;
use super::ChunkOut;
use ::shared::UnresolvedReference;
use std::cell::RefCell;
use std::sync::{mpsc, Arc};

#[derive(Default)]
struct Runner {
    events: RefCell<Vec<String>>,
    fail: bool,
}
impl ChunkRunner for Runner {
    fn run(
        &self,
        refs: &[UnresolvedReference],
        tick: &mut dyn FnMut(usize),
    ) -> Result<ChunkOut, String> {
        self.events
            .borrow_mut()
            .push(format!("run:{}", refs[0].reference_name));
        tick(1);
        tick(2);
        if self.fail {
            Err("runner broke".into())
        } else {
            Ok(ChunkOut::default())
        }
    }
    fn forget_supertypes(&self, ids: &[String]) {
        self.events
            .borrow_mut()
            .push(format!("forget:{}", ids.join(",")));
    }
}

/// Serves `queue` as worker `worker` on a scoped thread, hands each message it sends to `answers` on this thread
/// until `answered` of them came, then closes the queue so `serve` returns, checks it sent nothing more, and gives
/// back the runner.
fn serve_until(
    runner: Runner,
    queue: &Arc<ChunkQueue>,
    worker: usize,
    answered: usize,
    answers: &mut dyn FnMut(FromWorker),
) -> Runner {
    let (outbox, receive) = mpsc::channel();
    let runner = std::thread::scope(|scope| {
        let inbox = inbox(queue, worker);
        let serving = scope.spawn(move || {
            serve(worker, &runner, inbox, &outbox);
            runner
        });
        (0..answered).for_each(|_| answers(receive.recv().unwrap()));
        queue.close();
        serving.join().unwrap()
    });
    let extra = receive.try_recv();
    assert!(extra.is_err(), "serve sent more than {answered} answers: {extra:?}");
    runner
}

mod integration {
    use super::*;

    #[test]
    fn zit_serve_reports_ticks_then_done_and_respects_forget_order() {
        let queue = Arc::new(ChunkQueue::new(4));
        queue.forget(&["base".into()]);
        queue.push(5, chunks(&["call"]));
        let mut answers = Vec::new();
        let runner = serve_until(Runner::default(), &queue, 3, 3, &mut |answer| {
            answers.push(answer)
        });
        assert!(matches!(
            answers[0],
            FromWorker::Tick {
                worker: 3,
                batch: 5,
                resolved: 1
            }
        ));
        assert!(matches!(
            answers[1],
            FromWorker::Tick {
                worker: 3,
                batch: 5,
                resolved: 2
            }
        ));
        assert!(matches!(
            &answers[2],
            FromWorker::Done { batch: 5, index: 0, out } if *out == ChunkOut::default()
        ));
        assert_eq!(*runner.events.borrow(), ["forget:base", "run:call"]);
    }

    #[test]
    fn zit_serve_reports_the_runner_error_with_worker_and_chunk() {
        let queue = Arc::new(ChunkQueue::new(3));
        queue.push(8, chunks(&["bad"]));
        let mut answers = Vec::new();
        serve_until(
            Runner {
                fail: true,
                ..Runner::default()
            },
            &queue,
            2,
            3,
            &mut |answer| answers.push(answer),
        );
        assert!(matches!(
            answers[0],
            FromWorker::Tick {
                worker: 2,
                batch: 8,
                resolved: 1
            }
        ));
        assert!(matches!(
            answers[1],
            FromWorker::Tick {
                worker: 2,
                batch: 8,
                resolved: 2
            }
        ));
        assert!(matches!(
            &answers[2],
            FromWorker::Failed { worker: 2, batch: 8, index: 0, reason } if reason == "runner broke"
        ));
    }
}
