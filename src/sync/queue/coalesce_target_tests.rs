use super::coalesce_target::coalesce_target;
use super::queue_test_support::job;
use super::JobKind;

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
