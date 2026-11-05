use super::builder_test_support::{idle_shared, repo};
use super::FenceKind;

// Fork fences.ts:70-73: noting ownership repeatedly still records one owned lock.
#[test]
fn fence_note_writer_is_idempotent() {
    let root = repo("fence-note-writer");
    let name = root.to_string_lossy();
    let (shared, _) = idle_shared("fence-note-writer");
    let mut state = shared.lock();
    state.fences.fence(&name, FenceKind::Index, None).unwrap();
    let lease = state.fences.require_live(&name).unwrap();
    lease.note_writer();
    lease.note_writer();
    assert!(lease.writer());
    state.fences.release_all();
}
