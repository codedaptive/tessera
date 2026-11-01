use super::builder_test_support::idle_shared;
use super::finish_job::finish_job;
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use crate::sync::{JobKind, WatchSyncError};

#[test]
fn a_catch_up_that_ran_marks_its_hold_caught_up_and_its_waiters_get_the_outcome() {
    let (shared, _) = idle_shared("finish-catch-up");
    let mut state = shared.lock();
    let mut hold = Hold::opening(1);
    hold.phase = HoldPhase::Held;
    state.holds.insert("/r".into(), hold);
    let id = state.queue.enqueue(JobKind::CatchUp, "/r", &[]).unwrap();
    state.waiters.insert(id.clone(), 1);
    let job = state.queue.lease().unwrap();
    assert!(finish_job(&mut state, &job, Ok(None)).is_empty());
    assert!(state.holds["/r"].caught_up);
    assert_eq!(state.outcomes.get(&id), Some(&Ok(None)));
    assert!(state.queue.state().running.is_none());
}

#[test]
fn a_contended_catch_up_is_retried_and_not_yet_caught_up_and_an_unwaited_outcome_is_not_kept() {
    let (shared, _) = idle_shared("finish-contended");
    let mut state = shared.lock();
    state.holds.insert("/r".into(), Hold::opening(1));
    state.queue.enqueue(JobKind::CatchUp, "/r", &[]).unwrap();
    let job = state.queue.lease().unwrap();
    let notes = finish_job(&mut state, &job, Err(WatchSyncError::LockUnavailable("held".into())));
    assert!(notes.is_empty(), "{notes:?}");
    assert!(!state.holds["/r"].caught_up, "the retry still owes the catch-up");
    assert_eq!(state.queue.state().waiting.len(), 1, "the retry waits in the queue");
    assert!(state.outcomes.is_empty());
}

#[test]
fn a_catch_up_that_failed_for_good_settles_and_says_why() {
    let (shared, _) = idle_shared("finish-failed");
    let mut state = shared.lock();
    state.holds.insert("/r".into(), Hold::opening(1));
    state.queue.enqueue(JobKind::CatchUp, "/r", &[]).unwrap();
    let job = state.queue.lease().unwrap();
    let notes = finish_job(&mut state, &job, Err(WatchSyncError::Failed("disk full".into())));
    assert_eq!(notes, ["Catch-up sync failed for /r: disk full"]);
    assert!(state.holds["/r"].caught_up);
}
