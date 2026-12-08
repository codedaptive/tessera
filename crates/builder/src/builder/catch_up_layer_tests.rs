use std::path::Path;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use super::builder_test_support::{idle_shared, LIMIT};
use super::catch_up_layer::catch_up_layer;
use super::finish_job::finish_job;
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::job_outcome::JobOutcome;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::CatchUpOutcome;
use crate::JobKind;
use ::watch_sync::WatchSyncError;
use super::builder_test_support::default_key;

/// A service with no runner and `/r` held by this process, with the key it is held under.
fn held(name: &str) -> (Arc<ServiceShared>, String) {
    let (shared, _) = idle_shared(name);
    let key = root_key(Path::new("/r"));
    shared.lock().holds.insert(default_key(&key), Hold { phase: HoldPhase::Held, owner: true, ..Hold::opening(1) });
    (shared, key)
}

/// The number of `CatchUp` jobs of `key` waiting in the queue.
fn waiting_catch_ups(shared: &ServiceShared, key: &str) -> usize {
    shared.lock().queue.state().waiting.iter().filter(|job| job.kind == JobKind::CatchUp && job.root == key).count()
}

#[test]
fn a_root_not_held_is_not_held() {
    let (shared, _) = idle_shared("catch-up-layer-not-held");
    assert_eq!(
        catch_up_layer(&shared, "/nowhere", Duration::ZERO, None),
        Err(WatchSyncError::NotHeld("/nowhere is not held by the index builder".into()))
    );
}

#[test]
fn a_catch_up_still_waiting_at_the_bound_times_out_and_a_second_call_joins_it() {
    let (shared, key) = held("catch-up-layer-timed-out");
    assert_eq!(catch_up_layer(&shared, "/r", Duration::ZERO, None), Ok(CatchUpOutcome::TimedOut));
    assert_eq!(waiting_catch_ups(&shared, &key), 1, "the catch-up keeps waiting");
    assert_eq!(catch_up_layer(&shared, "/r", Duration::ZERO, None), Ok(CatchUpOutcome::TimedOut));
    assert_eq!(waiting_catch_ups(&shared, &key), 1, "the second call joined the waiting catch-up");
}

#[test]
fn a_catch_up_that_ends_within_the_bound_answers_by_its_outcome() {
    let rows: [(JobOutcome, Result<CatchUpOutcome, WatchSyncError>); 2] = [
        (Ok(None), Ok(CatchUpOutcome::CaughtUp)),
        (Err(WatchSyncError::Failed("disk full".into())), Err(WatchSyncError::Failed("disk full".into()))),
    ];
    for (outcome, expected) in rows {
        let (shared, key) = held("catch-up-layer-ended");
        let runner = {
            let shared = Arc::clone(&shared);
            // Stands in for the runner: once the catch-up is queued (its waiter is counted under the same lock), it
            // runs to `outcome`.
            thread::spawn(move || {
                let mut state = shared.lock();
                while !state.queue.state().waiting.iter().any(|job| job.root == key) {
                    state = shared.wait(state, LIMIT);
                }
                let job = state.queue.lease().unwrap();
                finish_job(&mut state, &job, outcome);
                shared.notify();
            })
        };
        assert_eq!(catch_up_layer(&shared, "/r", LIMIT, None), expected);
        runner.join().unwrap();
    }
}
