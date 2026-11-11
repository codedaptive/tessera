use std::sync::{mpsc, Arc};
use std::time::Duration;

use super::builder_test_support::{idle_shared, LONG};
use super::drain_root::drain_root;
use super::service_shared::ServiceShared;
use crate::JobKind;

/// How long a drain that must still be waiting is given to return wrongly. A correct drain cannot fail this wait;
/// a busy machine can only make it miss an early return, never fail a right one.
const STILL_WAITING: Duration = Duration::from_millis(200);

/// Runs `drain_root` on its own thread; the receiver gets one message when it returns.
fn drain_on_thread(shared: &Arc<ServiceShared>, root: &str) -> (mpsc::Receiver<()>, std::thread::JoinHandle<()>) {
    let (finished, done) = mpsc::channel();
    let (shared, root) = (shared.clone(), root.to_string());
    let worker = std::thread::spawn(move || {
        drain_root(&shared, &root);
        finished.send(()).unwrap();
    });
    (done, worker)
}

mod integration {
    use super::*;

    // Fork queue.ts:132-142; service.ts:123-126: a job of another root that reads this one (also_roots) is waited for.
    #[test]
    fn fence_drain_waits_for_a_job_whose_also_roots_name_the_root() {
        let (shared, _) = idle_shared("fence-drain-also");
        let job = {
            let mut state = shared.lock();
            let job = state.queue.enqueue_with_also_roots(JobKind::Sync, "/elsewhere", &[], &["/source".into()]).unwrap();
            state.queue.lease().unwrap();
            job
        };
        let (done, worker) = drain_on_thread(&shared, "/source");
        // Waited with the lock free, so a drain that returns while the job runs is seen here; a waiting drain passes.
        assert_eq!(done.recv_timeout(STILL_WAITING), Err(mpsc::RecvTimeoutError::Timeout), "drain returned under a running job");
        shared.lock().queue.complete(&job).unwrap();
        shared.notify();
        done.recv_timeout(LONG).unwrap();
        worker.join().unwrap();
    }

    // Fork queue.ts:132-142: another root's jobs, running or waiting, do not hold the drain.
    #[test]
    fn fence_drain_returns_at_once_for_another_root_job() {
        let (shared, _) = idle_shared("fence-drain-other");
        {
            let mut state = shared.lock();
            state.queue.enqueue(JobKind::Sync, "/busy", &[]).unwrap();
            state.queue.lease().unwrap();
            state.queue.enqueue(JobKind::Sync, "/waiting", &[]).unwrap();
        }
        let (done, worker) = drain_on_thread(&shared, "/idle");
        done.recv_timeout(LONG).unwrap();
        worker.join().unwrap();
        assert!(shared.lock().queue.state().running.is_some());
    }

    // Fork queue.ts:149-156: a closed queue's waiting jobs belong to the next builder and are not waited for.
    #[test]
    fn fence_drain_ignores_waiting_jobs_of_a_closed_queue() {
        let (shared, _) = idle_shared("fence-drain-closed");
        {
            let mut state = shared.lock();
            state.queue.enqueue(JobKind::Sync, "/waiting", &[]).unwrap();
            state.queue.close();
        }
        let (done, worker) = drain_on_thread(&shared, "/waiting");
        done.recv_timeout(LONG).unwrap();
        worker.join().unwrap();
        assert_eq!(shared.lock().queue.state().waiting.len(), 1);
    }
}
