use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;

// Fork fences.ts:98-101: fenced from the request until the locks are released, whatever the kind or ending.
#[test]
fn fence_is_fenced_from_fence_until_release() {
    let root = repo("fence-is-fenced");
    let name = root.to_string_lossy().into_owned();
    let alias = root.join(".");
    let (shared, _) = idle_shared("fence-is-fenced");
    let mut state = shared.lock();
    assert!(!state.fences.is_fenced(&root));
    for kind in [FenceKind::Index, FenceKind::Release] {
        state.fences.fence(&name, kind, None).unwrap();
        assert!(state.fences.is_fenced(&root));
        assert!(state.fences.is_fenced(&alias), "looked up by canonical root");
        state.fences.require_live(&name).unwrap().ending = true;
        assert!(state.fences.is_fenced(&root), "ending is still fenced");
        state.fences.release_all();
        assert!(!state.fences.is_fenced(&root));
    }
}
