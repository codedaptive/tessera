use super::coalesce_target::coalesce_target;
use super::queue_test_support::job;
use super::{JobKind, MAINTENANCE_ROOT};

#[test]
fn a_sync_joins_the_waiting_sync_of_its_root_only() {
    let waiting = [job("a", JobKind::Sync, "/a"), job("b", JobKind::CatchUp, "/b")];
    assert_eq!(coalesce_target(&waiting, JobKind::Sync, "/a").map(|j| j.id.as_str()), Some("a"));
    assert!(coalesce_target(&waiting, JobKind::Sync, "/b").is_none(), "a catch-up is not a sync");
    assert!(coalesce_target(&waiting, JobKind::Sync, "/c").is_none(), "another root");
}

#[test]
fn other_kinds_never_coalesce() {
    let waiting = [job("w", JobKind::WatchSync, "/a"), job("c", JobKind::CatchUp, "/a"), job("s", JobKind::Sync, "/a")];
    for kind in [JobKind::WatchSync, JobKind::CatchUp, JobKind::ColdBuild, JobKind::Seed, JobKind::Open, JobKind::Recover] {
        assert!(coalesce_target(&waiting, kind, "/a").is_none(), "{kind:?}");
    }
}

#[test]
fn a_maintenance_job_never_coalesces_even_with_its_own_kind_on_its_root() {
    let kinds = [
        JobKind::MaintainCleanUp,
        JobKind::MaintainTruncateWal,
        JobKind::MaintainRemoveGone,
        JobKind::MaintainPins,
        JobKind::MaintainKitRelease,
    ];
    let waiting: Vec<_> = kinds.iter().map(|&kind| job("m", kind, MAINTENANCE_ROOT)).collect();
    for kind in kinds {
        assert!(coalesce_target(&waiting, kind, MAINTENANCE_ROOT).is_none(), "{kind:?}");
    }
}
