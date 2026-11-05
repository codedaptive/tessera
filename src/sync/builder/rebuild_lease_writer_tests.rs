use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;

// Fork fences.ts:58-59, 75-77: the rebuild lock does not imply writer ownership.
#[test]
fn fence_a_new_lease_does_not_own_writer_pid() {
    let root = repo("fence-writer-default");
    let name = root.to_string_lossy();
    let (shared, _) = idle_shared("fence-writer-default");
    let mut state = shared.lock();
    state.fences.fence(&name, FenceKind::Index, None).unwrap();
    assert!(!state.fences.require_live(&name).unwrap().writer());
    state.fences.release_all();
}
