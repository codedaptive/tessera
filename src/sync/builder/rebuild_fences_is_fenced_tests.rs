use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;

// Fork fences.ts:99-101: fencing is independent of the lease's ending flag.
#[test]
fn fence_ending_lease_stays_fenced_until_released() {
    let root = repo("fence-ending-held");
    let name = root.to_string_lossy();
    let (shared, _) = idle_shared("fence-ending-held");
    let mut state = shared.lock();
    state.fences.fence(&name, FenceKind::Index, None).unwrap();
    state.fences.require_live(&name).unwrap().ending = true;
    assert!(state.fences.is_fenced(&root));
    state.fences.release_all();
    assert!(!state.fences.is_fenced(&root));
}
