use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;

// Fork fences.ts:63: retain the caller's root while comparing canonical keys.
#[test]
fn fence_lease_retains_root_spelling_and_distinguishes_successors() {
    let root = repo("fence-lease-identity");
    let alias = root.join(".").to_string_lossy().into_owned();
    let key = root.to_string_lossy().into_owned();
    let (shared, _) = idle_shared("fence-lease-identity");
    let mut state = shared.lock();
    state.fences.fence(&alias, FenceKind::Index, None).unwrap();
    let lease = state.fences.require_live(&key).unwrap();
    assert_eq!(lease.key, key);
    assert_eq!(lease.root, alias);
    let serial = lease.serial;
    state.fences.release_all();
    state.fences.fence(&key, FenceKind::Index, None).unwrap();
    assert_ne!(state.fences.require_live(&key).unwrap().serial, serial);
    state.fences.release_all();
}
