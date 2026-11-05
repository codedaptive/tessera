use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;
use crate::server::writer::is_rebuild_in_progress;

// Fork fences.ts:103-109: a same-pid rebuild record needs the service's registry.
#[test]
fn fence_rebuild_held_includes_this_service_fence() {
    let root = repo("fence-rebuild-held");
    let name = root.to_string_lossy();
    let (shared, _) = idle_shared("fence-rebuild-held");
    let mut state = shared.lock();
    assert!(!state.fences.rebuild_held(&root));
    state.fences.fence(&name, FenceKind::Index, None).unwrap();
    assert!(!is_rebuild_in_progress(&root));
    assert!(state.fences.rebuild_held(&root));
    state.fences.release_all();
    assert!(!state.fences.rebuild_held(&root));
}
