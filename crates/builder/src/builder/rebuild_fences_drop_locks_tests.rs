use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;
use ::host_lock::writer::{read_writer_lock, REBUILD_LOCK_FILE};

// Fork fences.ts:194-210: a lease's locks go once, and never those of a later lease of the same root.
#[test]
fn rit_fence_drop_locks_releases_its_own_lease_once() {
    let root = repo("fence-drop-locks");
    let name = root.to_string_lossy().into_owned();
    let (shared, _) = idle_shared("fence-drop-locks");
    let mut state = shared.lock();
    state.fences.fence(&name, FenceKind::Index, None).unwrap();
    let key = state.fences.require_live(&name).unwrap().key.clone();
    let first = state.fences.require_live(&name).unwrap().serial;
    state.fences.drop_locks(&key, first);
    assert!(!state.fences.is_fenced(&root));
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
    state.fences.fence(&name, FenceKind::Release, None).unwrap();
    state.fences.drop_locks(&key, first);
    assert!(state.fences.is_removing(&root), "the later lease is kept");
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE).unwrap().pid, std::process::id());
    state.fences.release_all();
}
