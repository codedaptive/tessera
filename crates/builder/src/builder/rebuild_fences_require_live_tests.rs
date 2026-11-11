use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;

// Fork fences.ts:148-150: no lease is refused with the caller's spelling of the root.
#[test]
fn fence_require_live_refuses_a_root_without_a_lease() {
    let (shared, _) = idle_shared("fence-live-none");
    let mut state = shared.lock();
    assert_eq!(
        state.fences.require_live("/no/such/lease").err(),
        Some("no index lease is held for /no/such/lease".to_string())
    );
}

// Fork fences.ts:151-152, 65-68: an ending lease is refused; a live one is handed out.
#[test]
fn fence_require_live_refuses_an_ending_lease() {
    let root = repo("fence-live-ending");
    let name = root.to_string_lossy().into_owned();
    let (shared, _) = idle_shared("fence-live-ending");
    let mut state = shared.lock();
    state.fences.fence(&name, FenceKind::Index, None).unwrap();
    assert_eq!(state.fences.require_live(&name).map(|lease| lease.kind), Ok(FenceKind::Index));
    state.fences.require_live(&name).unwrap().ending = true;
    assert_eq!(state.fences.require_live(&name).err(), Some(format!("the index lease for {name} ended")));
    state.fences.release_all();
}
