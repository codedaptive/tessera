use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;
use crate::server::writer::{read_writer_lock, REBUILD_LOCK_FILE};

// Fork fences.ts:195-210: only the named lease may release its locks, once.
#[test]
fn fence_drop_locks_ignores_a_successor_and_repeated_release() {
    let root = repo("fence-drop-serial");
    let key = root.to_string_lossy().into_owned();
    let (shared, _) = idle_shared("fence-drop-serial");
    let mut state = shared.lock();
    state.fences.fence(&key, FenceKind::Index, None).unwrap();
    let serial = state.fences.require_live(&key).unwrap().serial;
    state.fences.drop_locks(&key, serial);
    assert!(state.fences.leases.is_empty());
    state.fences.fence(&key, FenceKind::Release, None).unwrap();
    state.fences.drop_locks(&key, serial);
    assert!(state.fences.is_removing(&root));
    assert!(read_writer_lock(&root, REBUILD_LOCK_FILE).is_some());
    state.fences.release_all();
    state.fences.release_all();
    assert!(read_writer_lock(&root, REBUILD_LOCK_FILE).is_none());
}
