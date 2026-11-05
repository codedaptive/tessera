use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;

// Fork fences.ts:148-153, 65-68.
#[test]
fn fence_require_live_refuses_missing_and_ending_leases() {
    let root = repo("fence-live");
    let name = root.to_string_lossy().into_owned();
    let (shared, _) = idle_shared("fence-live");
    let mut state = shared.lock();
    assert_eq!(state.fences.require_live(&name).err(), Some(format!("no index lease is held for {name}")));
    state.fences.fence(&name, FenceKind::Index, None).unwrap();
    state.fences.require_live(&name).unwrap().ending = true;
    assert_eq!(state.fences.require_live(&name).err(), Some(format!("the index lease for {name} ended")));
    state.fences.release_all();
}

// Fork fences.ts:115-126.
#[test]
fn fence_removal_refusal_only_applies_to_release_lease_until_released() {
    let root = repo("fence-removing");
    let name = root.to_string_lossy().into_owned();
    let (shared, _) = idle_shared("fence-removing");
    let mut state = shared.lock();
    assert!(!state.fences.is_removing(&root));
    state.fences.fence(&name, FenceKind::Index, None).unwrap();
    assert!(!state.fences.is_removing(&root));
    assert_eq!(state.fences.refuse_if_removing(&name), Ok(()));
    state.fences.release_all();
    state.fences.fence(&name, FenceKind::Release, None).unwrap();
    assert!(state.fences.is_removing(&root));
    assert_eq!(state.fences.refuse_if_removing(&name), Err(format!("the index of {name} is being removed")));
    state.fences.release_all();
    assert!(!state.fences.is_removing(&root));
    assert_eq!(state.fences.refuse_if_removing(&name), Ok(()));
}
