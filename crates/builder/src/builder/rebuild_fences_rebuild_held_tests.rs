use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;

// Fork fences.ts:103-109: this service's own fence counts, though its rebuild.pid names this pid.
#[test]
fn rit_fence_rebuild_held_by_this_service_fence() {
    let root = repo("fence-held-own");
    let name = root.to_string_lossy().into_owned();
    let (shared, _) = idle_shared("fence-held-own");
    let mut state = shared.lock();
    assert!(!state.fences.rebuild_held(&root));
    state.fences.fence(&name, FenceKind::Index, None).unwrap();
    assert!(state.fences.rebuild_held(&root));
    state.fences.release_all();
    assert!(!state.fences.rebuild_held(&root));
}
