use super::watch_sync_test_support::{changed, locked, push, scripted, started, WAIT};
use crate::sync::git::fake_git::temp_dir;
use crate::sync::now_ms;

#[test]
fn a_seen_file_is_pending_until_a_sync_covering_it_commits() {
    let root = temp_dir("pending-files");
    let (runner, calls, _) = scripted(vec![Some(locked())], None);
    let (sync, _) = started(&root, runner);
    sync.shared.state.lock().unwrap().see("a.rs", now_ms() - 1);
    assert_eq!(sync.pending_files().iter().map(|p| p.path.as_str()).collect::<Vec<_>>(), ["a.rs"]);
    push(&sync, changed(&["a.rs"]));
    calls.recv_timeout(WAIT).unwrap();
    calls.recv_timeout(WAIT).unwrap();
    // The retry committed; the next push is taken in after its `finish`.
    push(&sync, changed(&["b.rs"]));
    calls.recv_timeout(WAIT).unwrap();
    assert!(sync.pending_files().iter().all(|p| p.path != "a.rs"), "{:?}", sync.pending_files());
}
