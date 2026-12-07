use super::lock_repair::LockRepair;
use super::removal_outcome::removal_outcome;
use ::host_lock::lockfile::LockRemoval;
use shared::PROGRAM_NAME;
use std::path::Path;

#[test]
fn zut_removed_maps_to_removed() {
    assert_eq!(removal_outcome(Path::new("/project/.codegraph/codegraph.lock"), LockRemoval::Removed), LockRepair::Removed { lock_path: "/project/.codegraph/codegraph.lock".into() });
}

#[test]
fn zut_gone_maps_to_none() {
    assert_eq!(removal_outcome(Path::new("/project/.codegraph/codegraph.lock"), LockRemoval::Gone), LockRepair::None { lock_path: "/project/.codegraph/codegraph.lock".into() });
}

#[test]
fn zut_changed_reports_contention_and_retry() {
    assert_eq!(removal_outcome(Path::new("/project/.codegraph/codegraph.lock"), LockRemoval::Changed), LockRepair::Contended { lock_path: "/project/.codegraph/codegraph.lock".into(), message: format!("/project/.codegraph/codegraph.lock changed while it was being checked, so a process may have taken it; nothing removed. Run `{PROGRAM_NAME} unlock` again.") });
}

#[test]
fn zut_busy_reports_takeover_and_retry() {
    assert_eq!(removal_outcome(Path::new("/project/.codegraph/codegraph.lock"), LockRemoval::Busy), LockRepair::Contended { lock_path: "/project/.codegraph/codegraph.lock".into(), message: format!("/project/.codegraph/codegraph.lock is being taken over by another process; nothing removed. Run `{PROGRAM_NAME} unlock` again.") });
}
