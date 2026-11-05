use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;

// Fork fences.ts:124-126: look up canonically but report the caller's spelling.
#[test]
fn fence_removal_error_keeps_the_given_root_spelling() {
    let root = repo("fence-removal-spelling");
    let alias = root.join(".").to_string_lossy().into_owned();
    let (shared, _) = idle_shared("fence-removal-spelling");
    let mut state = shared.lock();
    state.fences.fence(&root.to_string_lossy(), FenceKind::Release, None).unwrap();
    assert_eq!(state.fences.refuse_if_removing(&alias), Err(format!("the index of {alias} is being removed")));
    state.fences.release_all();
}
