use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;

// Fork fences.ts:115-118: an ending release still forbids opening the root.
#[test]
fn fence_ending_removal_is_still_removing() {
    let root = repo("fence-ending-removal");
    let name = root.to_string_lossy();
    let (shared, _) = idle_shared("fence-ending-removal");
    let mut state = shared.lock();
    state.fences.fence(&name, FenceKind::Release, None).unwrap();
    state.fences.require_live(&name).unwrap().ending = true;
    assert!(state.fences.is_removing(&root));
    state.fences.release_all();
    assert!(!state.fences.is_removing(&root));
}
