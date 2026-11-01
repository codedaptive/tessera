use super::JobKind;

#[test]
fn only_a_cold_build_is_in_the_cold_class() {
    assert!(JobKind::ColdBuild.is_cold());
    for kind in [JobKind::Sync, JobKind::CatchUp, JobKind::WatchSync, JobKind::Seed, JobKind::Recover, JobKind::Open] {
        assert!(!kind.is_cold(), "{kind:?} is a SYNC-class job");
    }
}
