use super::builder_test_support::{idle_shared, repo, OtherProcess};
use super::FenceKind;
use ::host_lock::writer::REBUILD_LOCK_FILE;

// Fork fences.ts:103-109: this service's own fence counts, though its rebuild.pid names this pid.
#[test]
fn fence_rebuild_held_by_this_service_fence() {
    let root = repo("fence-held-own");
    let name = root.to_string_lossy().into_owned();
    let (shared, _) = idle_shared("fence-held-own");
    let mut state = shared.lock();
    assert!(!state.fences.rebuild_held(&root));
    state.fences.fence(&name, FenceKind::Index, None).unwrap();
    assert!(state.fences.rebuild_held(&root));
    state.fences.release_all();
    assert!(!state.fences.rebuild_held(&root));
}

// Fork fences.ts:103-109: another live process's rebuild.pid counts with no fence here.
#[test]
fn fence_rebuild_held_by_another_live_process() {
    let root = repo("fence-held-foreign");
    let child = OtherProcess::start();
    child.holds(&root, REBUILD_LOCK_FILE);
    let (shared, _) = idle_shared("fence-held-foreign");
    let state = shared.lock();
    assert!(!state.fences.is_fenced(&root));
    assert!(state.fences.rebuild_held(&root));
}
