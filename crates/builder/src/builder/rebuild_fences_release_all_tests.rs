use std::path::Path;
use std::sync::Mutex;

use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;
use crate::JobKind;
use ::host_lock::writer::{
    read_writer_lock, release_writer_lock, try_acquire_writer_lock, WriterAcquire, REBUILD_LOCK_FILE, WRITER_LOCK_FILE,
};

/// Every release through the seam, as (root, lock file), across the tests of this file.
static RELEASES: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

fn recording_release(root: &Path, file: &str) {
    RELEASES.lock().unwrap().push((root.to_string_lossy().into_owned(), file.to_string()));
    release_writer_lock(root, file);
}

fn releases_of(root: &str) -> Vec<String> {
    RELEASES.lock().unwrap().iter().filter(|(of, _)| of == root).map(|(_, file)| file.clone()).collect()
}

// Fork fences.ts:173-182, 194-210: every lease ends without waiting for its jobs; writer.pid goes before
// rebuild.pid where the lease took it.
#[test]
fn rit_fence_release_all_ends_every_lease_writer_first_without_waiting() {
    let first = repo("fence-release-all-first");
    let second = repo("fence-release-all-second");
    let (first_name, second_name) = (first.to_string_lossy().into_owned(), second.to_string_lossy().into_owned());
    let (shared, _) = idle_shared("fence-release-all");
    let mut state = shared.lock();
    state.fences.release = recording_release;
    for name in [&first_name, &second_name] {
        state.fences.fence(name, FenceKind::Index, None).unwrap();
        let job = state.queue.enqueue(JobKind::Sync, name, &[]).unwrap();
        state.fences.require_live(name).unwrap().track(&job);
    }
    assert!(matches!(
        try_acquire_writer_lock(&first, "builder", WRITER_LOCK_FILE).unwrap(),
        WriterAcquire::Acquired { .. }
    ));
    state.fences.require_live(&first_name).unwrap().note_writer();
    state.queue.lease().unwrap();
    state.fences.release_all();
    assert_eq!(releases_of(&first_name), ["writer.pid", "rebuild.pid"]);
    assert_eq!(releases_of(&second_name), ["rebuild.pid"]);
    for (root, name) in [(&first, &first_name), (&second, &second_name)] {
        assert!(!state.fences.is_fenced(root));
        assert_eq!(state.fences.require_live(name).err(), Some(format!("no index lease is held for {name}")));
        assert_eq!(read_writer_lock(root, REBUILD_LOCK_FILE), None);
    }
    assert_eq!(read_writer_lock(&first, WRITER_LOCK_FILE), None);
    assert!(state.queue.state().running.is_some(), "the tracked jobs are left to the queue");
    assert_eq!(state.queue.state().waiting.len(), 1);
    state.fences.release_all();
    assert_eq!(releases_of(&first_name).len(), 2, "a second release_all releases nothing again");
}
