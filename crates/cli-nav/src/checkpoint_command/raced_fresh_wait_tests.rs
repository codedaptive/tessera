use super::{
    fresh_outcome::FreshOutcome, fresh_sync_failure::FreshSyncFailure,
    raced_fresh_wait::raced_fresh_wait, sync_race::SyncRace,
};
use std::{cell::Cell, collections::VecDeque, sync::mpsc, time::Duration};

fn run(
    pending: &[Option<usize>],
    races: Vec<SyncRace>,
    timeout: u64,
    poll: u64,
) -> (FreshOutcome, Vec<Duration>, Vec<u64>) {
    let mut pending: VecDeque<_> = pending.iter().copied().collect();
    let mut races: VecDeque<_> = races.into();
    let clock = Cell::new(100);
    let mut passed = Vec::new();
    let mut sleeps = Vec::new();
    let outcome = raced_fresh_wait(
        &mut || pending.pop_front().expect("unexpected measure"),
        &mut |remaining| {
            passed.push(remaining);
            let race = races.pop_front().expect("unexpected race");
            if matches!(&race, SyncRace::StillRunning(_)) {
                clock.set(clock.get() + u64::try_from(remaining.as_millis()).unwrap());
            }
            race
        },
        timeout,
        poll,
        &|| clock.get(),
        &mut |ms| {
            sleeps.push(ms);
            clock.set(clock.get() + ms);
        },
    );
    assert!(pending.is_empty(), "unconsumed measurements");
    assert!(races.is_empty(), "unconsumed races");
    (outcome, passed, sleeps)
}

#[test]
fn zut_fresh_at_once_does_not_race() {
    let (o, races, sleeps) = run(&[Some(0)], vec![], 1000, 250);
    assert_eq!((o.pending, o.waited_ms, o.timed_out, o.sync_error, o.settled.is_some()), (Some(0), 0, false, None, false));
    assert!(races.is_empty() && sleeps.is_empty());
}

#[test]
fn zut_successful_sync_receives_remaining_bound() {
    let (o, races, sleeps) = run(&[Some(2), Some(0)], vec![SyncRace::Done(Ok(()))], 1000, 250);
    assert_eq!((o.pending, o.waited_ms, o.timed_out, o.sync_error, o.settled.is_some()), (Some(0), 0, false, None, false));
    assert_eq!(races, vec![Duration::from_millis(1000)]);
    assert!(sleeps.is_empty());
}

#[test]
fn zut_contention_retries_after_each_poll() {
    let (o, races, sleeps) = run(
        &[Some(2), Some(2), Some(1), Some(0)],
        vec![SyncRace::Done(Err(FreshSyncFailure::LockContended)), SyncRace::Done(Err(FreshSyncFailure::LockContended)), SyncRace::Done(Ok(()))],
        1000, 250,
    );
    assert_eq!((o.pending, o.waited_ms, o.timed_out, o.sync_error, o.settled.is_some()), (Some(0), 500, false, None, false));
    assert_eq!(sleeps, vec![250, 250]);
    assert_eq!(races, vec![Duration::from_millis(1000), Duration::from_millis(750), Duration::from_millis(500)]);
}

#[test]
fn zut_deadline_bounds_sleep_and_unknown_pending_is_not_fresh() {
    let (o, races, sleeps) = run(&[None, None, Some(3)], vec![SyncRace::Done(Ok(())), SyncRace::Done(Ok(()))], 300, 250);
    assert_eq!((o.pending, o.waited_ms, o.timed_out, o.sync_error, o.settled.is_some()), (Some(3), 300, true, None, false));
    assert_eq!(sleeps, vec![250, 50]);
    assert_eq!(races, vec![Duration::from_millis(300), Duration::from_millis(50)]);
}

#[test]
fn zut_sync_failure_remeasures_and_stops() {
    let (o, races, sleeps) = run(&[Some(2), Some(1)], vec![SyncRace::Done(Err(FreshSyncFailure::Failed("boom".into())))], 1000, 250);
    assert_eq!((o.pending, o.waited_ms, o.timed_out, o.sync_error.as_deref(), o.settled.is_some()), (Some(1), 0, false, Some("boom"), false));
    assert_eq!(races, vec![Duration::from_millis(1000)]);
    assert!(sleeps.is_empty());
}

#[test]
fn zut_empty_sync_failure_gets_default_message() {
    let (o, races, sleeps) = run(&[Some(2), None], vec![SyncRace::Done(Err(FreshSyncFailure::Failed(String::new())))], 1000, 250);
    assert_eq!((o.pending, o.waited_ms, o.timed_out, o.sync_error.as_deref(), o.settled.is_some()), (None, 0, false, Some("sync failed"), false));
    assert_eq!(races, vec![Duration::from_millis(1000)]);
    assert!(sleeps.is_empty());
}

#[test]
fn zut_still_running_remeasures_and_returns_receiver() {
    let (tx, rx) = mpsc::channel();
    let (o, races, sleeps) = run(&[Some(2), Some(1)], vec![SyncRace::StillRunning(rx)], 1000, 250);
    assert_eq!((o.pending, o.waited_ms, o.timed_out, o.sync_error), (Some(1), 1000, true, None));
    assert_eq!(races, vec![Duration::from_millis(1000)]);
    assert!(sleeps.is_empty());
    tx.send(Ok(())).unwrap();
    assert_eq!(o.settled.unwrap().recv().unwrap(), Ok(()));
}

#[test]
fn zut_zero_timeout_reports_pending_without_racing() {
    let (o, races, sleeps) = run(&[Some(3)], vec![], 0, 250);
    assert_eq!((o.pending, o.waited_ms, o.timed_out, o.sync_error, o.settled.is_some()), (Some(3), 0, true, None, false));
    assert!(races.is_empty() && sleeps.is_empty());
}

#[test]
fn zut_zero_timeout_with_zero_pending_is_fresh() {
    let (o, races, sleeps) = run(&[Some(0)], vec![], 0, 250);
    assert_eq!((o.pending, o.waited_ms, o.timed_out, o.sync_error, o.settled.is_some()), (Some(0), 0, false, None, false));
    assert!(races.is_empty() && sleeps.is_empty());
}

#[test]
fn zut_contention_then_empty_failure_retries_and_reports_default() {
    let (o, races, sleeps) = run(
        &[Some(2), Some(2), None],
        vec![SyncRace::Done(Err(FreshSyncFailure::LockContended)), SyncRace::Done(Err(FreshSyncFailure::Failed(String::new())))],
        1000, 250,
    );
    assert_eq!((o.pending, o.waited_ms, o.timed_out, o.sync_error.as_deref(), o.settled.is_some()), (None, 250, false, Some("sync failed"), false));
    assert_eq!(races, vec![Duration::from_millis(1000), Duration::from_millis(750)]);
    assert_eq!(sleeps, vec![250]);
}

#[test]
fn zut_race_deadline_uses_waits_first_clock_read() {
    let reads = Cell::new(0);
    let mut pending = VecDeque::from([Some(2), Some(0)]);
    let mut races = Vec::new();
    let mut sleeps = Vec::new();
    let outcome = raced_fresh_wait(
        &mut || pending.pop_front().expect("unexpected measure"),
        &mut |remaining| {
            races.push(remaining);
            SyncRace::Done(Ok(()))
        },
        1000,
        250,
        &|| {
            let n = reads.get();
            reads.set(n + 1);
            if n == 0 { 100 } else { 120 }
        },
        &mut |ms| sleeps.push(ms),
    );
    assert!(pending.is_empty());
    assert_eq!(races, vec![Duration::from_millis(980)]);
    assert!(sleeps.is_empty());
    assert_eq!((outcome.pending, outcome.waited_ms, outcome.timed_out, outcome.sync_error, outcome.settled.is_some()), (Some(0), 20, false, None, false));
}
