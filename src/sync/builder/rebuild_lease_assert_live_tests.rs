use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;

// Fork fences.ts:65-68: released and ending each refuse independently.
#[test]
fn fence_lease_assert_live_rejects_released_and_ending_states() {
    let root = repo("fence-assert-live");
    let name = root.to_string_lossy();
    let (shared, _) = idle_shared("fence-assert-live");
    let mut state = shared.lock();
    state.fences.fence(&name, FenceKind::Index, None).unwrap();
    let lease = state.fences.require_live(&name).unwrap();
    assert_eq!(lease.assert_live(), Ok(()));
    lease.released = true;
    assert_eq!(lease.assert_live(), Err(format!("the index lease for {name} ended")));
    lease.released = false;
    lease.ending = true;
    assert_eq!(lease.assert_live(), Err(format!("the index lease for {name} ended")));
    state.fences.release_all();
}
