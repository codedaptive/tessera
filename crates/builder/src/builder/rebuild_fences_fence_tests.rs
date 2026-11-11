use super::builder_test_support::{idle_shared, repo, OtherProcess};
use super::{FenceKind, REBUILD_IN_PROGRESS_MESSAGE};
use crate::{JobKind, QueuedJob};
use ::host_lock::writer::{read_writer_lock, release_writer_lock, try_acquire_writer_lock, WriterAcquire, REBUILD_LOCK_FILE};

fn cold_build_of(root: &str) -> QueuedJob {
    QueuedJob {
        id: "cold".into(),
        kind: JobKind::ColdBuild,
        root: root.into(),
        paths: vec![],
        also_roots: vec![],
        attempt: 0,
        not_before_ms: 0,
    }
}

// Fork fences.ts:134-136: a second fence of the same root, under another spelling, is refused.
#[test]
fn fence_refuses_a_root_already_fenced() {
    let root = repo("fence-twice");
    let (shared, _) = idle_shared("fence-twice");
    let name = root.to_string_lossy().into_owned();
    let alias = root.join(".").to_string_lossy().into_owned();
    let mut state = shared.lock();
    assert_eq!(state.fences.fence(&name, FenceKind::Index, None), Ok(()));
    assert_eq!(
        state.fences.fence(&alias, FenceKind::Release, None),
        Err("Another index rebuild is already in progress.".to_string())
    );
    assert!(!state.fences.is_removing(&root), "the first lease, an index fence, is kept");
    state.fences.release_all();
}

// Fork fences.ts:137: another live process's rebuild.pid refuses the fence and stays its own.
#[test]
fn fence_refuses_another_live_process_rebuild_lock() {
    let root = repo("fence-foreign");
    let child = OtherProcess::start();
    child.holds(&root, REBUILD_LOCK_FILE);
    let (shared, _) = idle_shared("fence-foreign");
    let mut state = shared.lock();
    assert_eq!(
        state.fences.fence(&root.to_string_lossy(), FenceKind::Index, None),
        Err(REBUILD_IN_PROGRESS_MESSAGE.to_string())
    );
    assert!(!state.fences.is_fenced(&root));
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE).unwrap().pid, child.0.id());
}

// Fork fences.ts:138-142: this pid's rebuild.pid under a running cold build of the root is in use, not a leftover.
#[test]
fn fence_refuses_this_process_running_cold_build_of_the_root() {
    let root = repo("fence-cold");
    let (shared, _) = idle_shared("fence-cold");
    let name = root.to_string_lossy().into_owned();
    assert!(matches!(
        try_acquire_writer_lock(&root, "rebuild", REBUILD_LOCK_FILE).unwrap(),
        WriterAcquire::Acquired { .. }
    ));
    let running = cold_build_of(&name);
    let mut state = shared.lock();
    assert_eq!(
        state.fences.fence(&name, FenceKind::Index, Some(&running)),
        Err("Another index rebuild is already in progress.".to_string())
    );
    assert!(!state.fences.is_fenced(&root));
    release_writer_lock(&root, REBUILD_LOCK_FILE);
}

// Fork fences.ts:131-132, 140-144: with nothing running, this pid's rebuild.pid is a leftover and is adopted.
#[test]
fn fence_adopts_this_process_leftover_rebuild_lock() {
    let root = repo("fence-leftover");
    let (shared, _) = idle_shared("fence-leftover");
    assert!(matches!(
        try_acquire_writer_lock(&root, "rebuild", REBUILD_LOCK_FILE).unwrap(),
        WriterAcquire::Acquired { .. }
    ));
    let mut state = shared.lock();
    assert_eq!(state.fences.fence(&root.to_string_lossy(), FenceKind::Index, None), Ok(()));
    assert!(state.fences.is_fenced(&root));
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE).unwrap().pid, std::process::id());
    state.fences.release_all();
}

// Fork fences.ts:143-144: a fence takes rebuild.pid under this pid.
#[test]
fn fence_takes_the_rebuild_lock() {
    let root = repo("fence-takes");
    let (shared, _) = idle_shared("fence-takes");
    let mut state = shared.lock();
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
    assert_eq!(state.fences.fence(&root.to_string_lossy(), FenceKind::Release, None), Ok(()));
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE).unwrap().pid, std::process::id());
    state.fences.release_all();
    assert_eq!(read_writer_lock(&root, REBUILD_LOCK_FILE), None);
}
