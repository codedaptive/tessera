use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;

// Fork fences.ts:120-126: the refusal names the root as the caller spelled it.
#[test]
fn fence_refuse_if_removing_refuses_only_a_removal() {
    let root = repo("fence-refuse-removing");
    let name = root.to_string_lossy().into_owned();
    let alias = root.join(".").to_string_lossy().into_owned();
    let (shared, _) = idle_shared("fence-refuse-removing");
    let mut state = shared.lock();
    assert_eq!(state.fences.refuse_if_removing(&name), Ok(()));
    state.fences.fence(&name, FenceKind::Index, None).unwrap();
    assert_eq!(state.fences.refuse_if_removing(&name), Ok(()));
    state.fences.release_all();
    state.fences.fence(&name, FenceKind::Release, None).unwrap();
    assert_eq!(state.fences.refuse_if_removing(&alias), Err(format!("the index of {alias} is being removed")));
    state.fences.release_all();
    assert_eq!(state.fences.refuse_if_removing(&name), Ok(()));
}
