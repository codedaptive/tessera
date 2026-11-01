//! `WatchSync` on a real watcher and a real store: the store follows edits, adds and deletes within the debounce
//! plus the sync time; a held writer lock gives retries, then a degrade, then a re-arm that catches up; a burst over
//! 500 paths gives one full sync. Every wait is on a committed sync or a degrade, never a sleep.

use std::fs;
use std::sync::atomic::Ordering;
use std::time::Duration;

use crate::support::{temp_tree, write};
use crate::watch_sync_support::{has_node, indexed, live, until};

/// What a sync of a few files may take on top of the debounce, in a debug build on a loaded machine.
const SYNC_BUDGET: Duration = Duration::from_secs(3);
/// How long any one wait may take before the test fails.
const LIMIT: Duration = Duration::from_secs(10);

#[test]
fn the_store_follows_an_edit_an_add_and_a_delete() {
    let tree = temp_tree("watch-sync-follow");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    write(&repo, "src/b.rs", "pub fn b() {}\n");
    let debounce = Duration::from_millis(200);
    let live = live(&repo, &tree.root.join("index.db"), debounce);

    write(&repo, "src/a.rs", "pub fn a() {}\npub fn a2() {}\n");
    let edit = until(&live, LIMIT, |store| has_node(store, "src/a.rs", "a2"));
    write(&repo, "src/c.rs", "pub fn c() {}\n");
    let add = until(&live, LIMIT, |store| indexed(store, "src/c.rs"));
    fs::remove_file(repo.join("src/b.rs")).unwrap();
    let delete = until(&live, LIMIT, |store| !indexed(store, "src/b.rs"));

    for (step, took) in [("edit", edit), ("add", add), ("delete", delete)] {
        assert!(took <= debounce + SYNC_BUDGET, "{step} took {took:?}");
    }
    let calls = live.calls.lock().unwrap();
    assert!(calls.iter().all(|c| !c.full_rescan), "plain file events sync by name: {calls:?}");
}

#[test]
fn a_held_writer_lock_retries_then_degrades_then_rearms_and_catches_up() {
    let tree = temp_tree("watch-sync-lock");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let live = live(&repo, &tree.root.join("index.db"), Duration::from_millis(50));
    live.held.store(true, Ordering::SeqCst);

    write(&repo, "src/a.rs", "pub fn a() {}\npub fn a2() {}\n");
    let reason = live.degrades.recv_timeout(LIMIT).expect("a degrade past the retry budget");
    assert!(reason.contains("file lock held by another process past the retry budget; auto-sync disabled"));
    assert!(!live.sync.is_active() && live.sync.pending_files().is_empty());
    assert_eq!(live.sync.degraded_reason().as_deref(), Some(reason.as_str()));
    {
        let calls = live.calls.lock().unwrap();
        assert_eq!(calls.len(), 6, "the first try and five retries: {calls:?}");
        assert!(calls.iter().all(|c| c.changed == ["src/a.rs"]), "the same paths each time: {calls:?}");
    }

    write(&repo, "src/b.rs", "pub fn b() {}\n");
    live.held.store(false, Ordering::SeqCst);
    assert!(live.sync.rearm_after_lock_contention());
    assert!(live.sync.is_active() && live.sync.degraded_reason().is_some(), "the banner stays until the catch-up");
    until(&live, LIMIT, |store| has_node(store, "src/a.rs", "a2") && indexed(store, "src/b.rs"));
    assert!(live.calls.lock().unwrap()[6].full_rescan, "the catch-up is a full sync");

    write(&repo, "src/a.rs", "pub fn a() {}\npub fn a3() {}\n");
    until(&live, LIMIT, |store| has_node(store, "src/a.rs", "a3"));
    assert!(live.sync.degraded_reason().is_none() && !live.sync.is_recovering_from_lock());
}

#[test]
fn a_burst_over_500_paths_is_one_full_sync() {
    let tree = temp_tree("watch-sync-burst");
    let repo = tree.root.join("repo");
    write(&repo, "src/seed.rs", "pub fn seed() {}\n");
    let live = live(&repo, &tree.root.join("index.db"), Duration::from_millis(1000));
    for i in 0..501 {
        fs::write(repo.join(format!("src/f{i}.rs")), format!("pub fn f{i}() {{}}\n")).unwrap();
    }
    until(&live, LIMIT, |store| store.file_hashes().unwrap().len() == 502);
    let calls = live.calls.lock().unwrap();
    assert!(calls[0].full_rescan, "past the ceiling the first sync is a full one: {:?}", calls[0]);
    assert_eq!(calls.iter().filter(|c| c.full_rescan).count(), 1, "one full sync");
}
