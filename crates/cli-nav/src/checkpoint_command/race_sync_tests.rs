use super::{fresh_sync_failure::FreshSyncFailure, race_sync::race_sync, sync_race::SyncRace};
use std::{sync::mpsc, time::Duration};

/// A bound no thread reaches: `recv_timeout` returns the moment the sync sends or its thread dies.
const UNREACHED: Duration = Duration::from_secs(3600);

#[test]
fn immediate_result_is_done() {
    assert!(matches!(race_sync(|| Ok(()), UNREACHED), SyncRace::Done(Ok(()))));
}

#[test]
fn blocked_sync_returns_receiver_and_finishes_after_release() {
    let (release, blocked) = mpsc::channel();
    let result = race_sync(move || { blocked.recv().unwrap(); Ok(()) }, Duration::ZERO);
    let SyncRace::StillRunning(receiver) = result else { panic!("expected still running") };
    release.send(()).unwrap();
    assert_eq!(receiver.recv().unwrap(), Ok(()));
}

#[test]
fn panic_becomes_sync_failed() {
    assert!(matches!(race_sync(|| panic!("sync panic"), UNREACHED), SyncRace::Done(Err(FreshSyncFailure::Failed(message))) if message == "sync failed"));
}
