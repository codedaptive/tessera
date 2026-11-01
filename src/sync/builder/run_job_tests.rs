use super::builder_test_support::idle_shared;
use super::run_job::run_job;
use crate::sync::{JobKind, QueuedJob, WatchSyncError};

#[test]
fn the_kinds_of_later_features_are_not_available_yet() {
    let (shared, _) = idle_shared("run-job-later");
    for (kind, name) in [
        (JobKind::Seed, "seed"),
        (JobKind::Recover, "recover"),
        (JobKind::Teardown, "teardown"),
        (JobKind::Housekeeping, "housekeeping"),
    ] {
        let job = QueuedJob { id: "x".into(), kind, root: "/r".into(), paths: vec![], attempt: 0, not_before_ms: 0 };
        assert_eq!(
            run_job(&shared, &job),
            Err(WatchSyncError::Failed(format!("{name} jobs are not available yet")))
        );
    }
}

#[test]
fn a_sync_of_a_root_not_held_is_refused_and_an_open_of_one_does_nothing() {
    let (shared, _) = idle_shared("run-job-unheld");
    let job = |kind| QueuedJob { id: "x".into(), kind, root: "/r".into(), paths: vec![], attempt: 0, not_before_ms: 0 };
    assert_eq!(
        run_job(&shared, &job(JobKind::Sync)),
        Err(WatchSyncError::Failed("/r was released by the index builder".into()))
    );
    assert_eq!(run_job(&shared, &job(JobKind::Open)), Ok(None));
}
