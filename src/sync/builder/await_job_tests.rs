use super::await_job::await_job;
use super::builder_test_support::idle_shared;
use crate::sync::WatchSyncError;

#[test]
fn a_kept_outcome_is_returned_and_dropped_after_its_last_waiter() {
    let (shared, _) = idle_shared("await-outcome");
    let mut state = shared.lock();
    // Another caller waits on the job too.
    state.waiters.insert("job".into(), 1);
    state.outcomes.insert("job".into(), Ok(None));
    let (mut state, outcome) = await_job(&shared, state, "job", &|_| None);
    assert_eq!(outcome, Ok(None));
    assert_eq!(state.waiters.get("job"), Some(&1), "the other waiter still has to take it");
    assert!(state.outcomes.contains_key("job"));
    // That caller gone, the next waiter to take the outcome is the last.
    state.waiters.remove("job");
    let (state, again) = await_job(&shared, state, "job", &|_| None);
    assert_eq!(again, Ok(None));
    assert!(state.waiters.is_empty() && state.outcomes.is_empty(), "the last waiter drops it");
}

#[test]
fn an_abandoned_wait_fails_with_its_reason_and_a_stopping_service_with_its_own() {
    let (shared, _) = idle_shared("await-abandon");
    let state = shared.lock();
    let (mut state, outcome) = await_job(&shared, state, "job", &|_| Some("released".into()));
    assert_eq!(outcome, Err(WatchSyncError::Failed("released".into())));
    assert!(state.waiters.is_empty());
    state.stopping = true;
    let (_state, outcome) = await_job(&shared, state, "job", &|_| None);
    assert_eq!(outcome, Err(WatchSyncError::Failed("the index builder is stopping".into())));
}
