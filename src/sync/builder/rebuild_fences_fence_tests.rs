use super::builder_test_support::{idle_shared, repo, OtherProcess};
use super::{FenceKind, REBUILD_IN_PROGRESS_MESSAGE};
use crate::server::writer::{read_writer_lock, try_acquire_writer_lock, WriterAcquire, REBUILD_LOCK_FILE};
use crate::sync::JobKind;

// Fork fences.ts:134-145.
#[test]
fn fence_refuses_a_second_fence_on_the_same_canonical_root() {
    let root = repo("fence-twice");
    let (shared, _) = idle_shared("fence-twice");
    let name = root.to_string_lossy();
    let alias = root.join(".").to_string_lossy().into_owned();
    let mut state = shared.lock();
    assert_eq!(state.fences.fence(&name, FenceKind::Index, None), Ok(()));
    assert!(state.fences.is_fenced(&root));
    assert!(state.fences.rebuild_held(&root));
    assert_eq!(state.fences.fence(&alias, FenceKind::Release, None), Err(REBUILD_IN_PROGRESS_MESSAGE.into()));
    state.fences.release_all();
}

// Fork fences.ts:134-145.
#[test]
fn fence_refuses_another_live_process_rebuild_lock() {
    let root = repo("fence-foreign");
    let child = OtherProcess::start();
    child.holds(&root, REBUILD_LOCK_FILE);
    let (shared, _) = idle_shared("fence-foreign");
    let mut state = shared.lock();
    assert!(state.fences.rebuild_held(&root));
    assert_eq!(state.fences.fence(&root.to_string_lossy(), FenceKind::Index, None), Err(REBUILD_IN_PROGRESS_MESSAGE.into()));
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE).unwrap().pid, child.0.id());
}

// Fork fences.ts:138-143.
#[test]
fn fence_refuses_this_process_running_cold_build() {
    let root = repo("fence-cold");
    let (shared, _) = idle_shared("fence-cold");
    let name = root.to_string_lossy().into_owned();
    assert!(matches!(try_acquire_writer_lock(&root, "rebuild", REBUILD_LOCK_FILE).unwrap(), WriterAcquire::Acquired { .. }));
    let mut state = shared.lock();
    state.queue.enqueue(JobKind::ColdBuild, &name, &[]).unwrap();
    let running = state.queue.lease().unwrap();
    assert_eq!(state.fences.fence(&name, FenceKind::Index, Some(&running)), Err(REBUILD_IN_PROGRESS_MESSAGE.into()));
    crate::server::writer::release_writer_lock(&root, REBUILD_LOCK_FILE);
}

// Fork fences.ts:129-145.
#[test]
fn fence_adopts_this_process_leftover_rebuild_lock() {
    let root = repo("fence-leftover");
    let (shared, _) = idle_shared("fence-leftover");
    assert!(matches!(try_acquire_writer_lock(&root, "rebuild", REBUILD_LOCK_FILE).unwrap(), WriterAcquire::Acquired { .. }));
    let mut state = shared.lock();
    assert_eq!(state.fences.fence(&root.to_string_lossy(), FenceKind::Index, None), Ok(()));
    assert!(state.fences.is_fenced(&root));
    state.fences.release_all();
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
}
