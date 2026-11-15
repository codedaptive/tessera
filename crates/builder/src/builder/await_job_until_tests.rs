use std::time::Instant;

use super::await_job_until::await_job_until;
use super::builder_test_support::idle_shared;
use ::watch_sync::WatchSyncError;

mod integration {
    use super::*;

    #[test]
    fn zit_a_passed_deadline_with_no_outcome_fails_at_once_and_counts_no_waiter() {
        let (shared, _) = idle_shared("await-until-passed");
        let state = shared.lock();
        // Taken before the call, so it has passed by the time the wait looks at it.
        let deadline = Instant::now();
        let (state, outcome) = await_job_until(&shared, state, "job", Some(deadline), &|_| None);
        assert_eq!(outcome, Err(WatchSyncError::Failed("the wait for the job outlasted its deadline".into())));
        assert!(state.waiters.is_empty(), "the waiter left: {:?}", state.waiters);
    }

    #[test]
    fn zit_a_recorded_outcome_wins_over_a_passed_deadline() {
        let (shared, _) = idle_shared("await-until-recorded");
        let mut state = shared.lock();
        state.outcomes.insert("job".into(), Err(WatchSyncError::Failed("seed failed".into())));
        let deadline = Instant::now();
        let (state, outcome) = await_job_until(&shared, state, "job", Some(deadline), &|_| None);
        assert_eq!(outcome, Err(WatchSyncError::Failed("seed failed".into())));
        assert!(state.waiters.is_empty() && state.outcomes.is_empty(), "the last waiter drops it");
    }

    #[test]
    fn zit_an_abandon_reason_wins_over_a_passed_deadline() {
        let (shared, _) = idle_shared("await-until-abandon");
        let state = shared.lock();
        let deadline = Instant::now();
        let (_state, outcome) = await_job_until(&shared, state, "job", Some(deadline), &|_| Some("released".into()));
        assert_eq!(outcome, Err(WatchSyncError::Failed("released".into())));
    }
}
