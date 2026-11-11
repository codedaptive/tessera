use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;

// Fork fences.ts:111-118: only a release fence not yet released is a removal; ending does not end it.
#[test]
fn fence_is_removing_only_for_a_release_fence() {
    let root = repo("fence-is-removing");
    let name = root.to_string_lossy().into_owned();
    let (shared, _) = idle_shared("fence-is-removing");
    let mut state = shared.lock();
    assert!(!state.fences.is_removing(&root), "no fence");
    for (kind, removing) in [(FenceKind::Index, false), (FenceKind::Release, true)] {
        state.fences.fence(&name, kind, None).unwrap();
        assert_eq!(state.fences.is_removing(&root), removing, "{kind:?}");
        state.fences.require_live(&name).unwrap().ending = true;
        assert_eq!(state.fences.is_removing(&root), removing, "{kind:?} ending");
        state.fences.release_all();
        assert!(!state.fences.is_removing(&root), "{kind:?} released");
    }
}
