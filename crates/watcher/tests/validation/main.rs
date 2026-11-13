//! The watcher crate's validation tests: a live `FileWatcher` on the OS's real file events, run in release by
//! `GROUP=validation` only. Debounces are short (100 to 300 ms); positive waits are on the change set
//! itself under the file-event hang guard, not a delivery bound. The "nothing yet" windows stay a few debounces.
//! Which of `added` and `changed` a new file lands in is only a hint on macOS (see `ChangeSet`), so the tests check
//! `read_again`, including every burst path in its first change set. A test that checks named paths also accepts a
//! full rescan request, which reads the whole tree, and logs which outcome it saw.

mod support;

use std::fs;
use std::time::Duration;

use crate::support::{next, read_again, temp_tree, watch, write};

const QUICK: Duration = Duration::from_millis(100);

#[test]
fn a_created_file_arrives_to_be_read() {
    let tree = temp_tree("live-create");
    let (_watcher, sets) = watch(&tree.root, QUICK);
    write(&tree.root, "a.rs", "fn a() {}");
    let set = next(&sets);
    // An OS overflow or a late temp-root event's tree refresh can request a full rescan instead, which reads a.rs too.
    if set.full_rescan {
        eprintln!("outcome: a full rescan was requested: {set:?}");
    } else {
        eprintln!("outcome: the created path was named: {set:?}");
        assert_eq!(read_again(&set), ["a.rs"], "{set:?}");
        assert!(set.removed.is_empty(), "{set:?}");
    }
}

#[test]
fn a_modified_file_arrives_to_be_read_again() {
    let tree = temp_tree("live-modify");
    write(&tree.root, "a.rs", "fn a() {}");
    let (_watcher, sets) = watch(&tree.root, QUICK);
    write(&tree.root, "a.rs", "fn a() { 1 }");
    let set = next(&sets);
    // macOS can report a write to an existing file as a create; either way it is read again, never removed. An OS
    // overflow or a late temp-root event's tree refresh can request a full rescan instead, which reads a.rs too.
    if set.full_rescan {
        eprintln!("outcome: a full rescan was requested: {set:?}");
    } else {
        eprintln!("outcome: the modified path was named: {set:?}");
        assert_eq!(read_again(&set), ["a.rs"], "{set:?}");
        assert!(set.removed.is_empty(), "{set:?}");
    }
}

#[test]
fn a_deleted_file_arrives_as_removed() {
    let tree = temp_tree("live-delete");
    write(&tree.root, "a.rs", "fn a() {}");
    let (_watcher, sets) = watch(&tree.root, QUICK);
    fs::remove_file(tree.root.join("a.rs")).unwrap();
    let set = next(&sets);
    // An OS overflow or a late temp-root event's tree refresh can request a full rescan instead, which finds a.rs gone.
    if set.full_rescan {
        eprintln!("outcome: a full rescan was requested: {set:?}");
    } else {
        eprintln!("outcome: the deleted path was named: {set:?}");
        assert_eq!(set.removed, ["a.rs"], "{set:?}");
        assert!(set.added.is_empty() && set.changed.is_empty(), "{set:?}");
    }
}

#[test]
fn a_burst_is_coalesced_into_one_change_set() {
    let tree = temp_tree("live-burst");
    let (_watcher, sets) = watch(&tree.root, Duration::from_millis(300));
    let names: Vec<String> = (0..6).map(|i| format!("m{i}.rs")).collect();
    for name in &names {
        write(&tree.root, name, "fn m() {}");
    }
    let set = next(&sets);
    // An OS overflow or a late temp-root event's tree refresh can request a full rescan instead, which reads every
    // file of the burst too.
    if set.full_rescan {
        eprintln!("outcome: a full rescan was requested: {set:?}");
    } else {
        eprintln!("outcome: the burst paths were named: {set:?}");
        assert_eq!(read_again(&set), names, "every file of the burst in the first change set: {set:?}");
        assert!(set.removed.is_empty(), "{set:?}");
    }
}

#[test]
fn ignored_paths_produce_nothing() {
    let tree = temp_tree("live-ignored");
    write(&tree.root, ".gitignore", "gen/\n");
    fs::create_dir_all(tree.root.join("node_modules/pkg")).unwrap();
    fs::create_dir_all(tree.root.join("gen")).unwrap();
    fs::create_dir_all(tree.root.join(".codegraph")).unwrap();
    let (_watcher, sets) = watch(&tree.root, QUICK);
    write(&tree.root, "node_modules/pkg/index.js", "x");
    write(&tree.root, "gen/out.rs", "x");
    write(&tree.root, ".codegraph/tessera.db", "x");
    write(&tree.root, "notes.txt", "x");
    write(&tree.root, "src.rs", "fn s() {}");
    let set = next(&sets);
    // An OS overflow or a late temp-root event's tree refresh can request a full rescan instead, which applies the
    // same ignore rules when it reads the tree.
    if set.full_rescan {
        eprintln!("outcome: a full rescan was requested: {set:?}");
    } else {
        eprintln!("outcome: the paths were named: {set:?}");
        assert_eq!(read_again(&set), ["src.rs"], "only the source file in scope: {set:?}");
        assert!(set.removed.is_empty(), "{set:?}");
    }
}

#[test]
fn a_git_operation_holds_the_change_set_until_it_ends() {
    let tree = temp_tree("live-git-quiet");
    fs::create_dir_all(tree.root.join(".git")).unwrap();
    write(&tree.root, ".git/index.lock", "");
    let (_watcher, sets) = watch(&tree.root, QUICK);
    write(&tree.root, "a.rs", "fn a() {}");
    assert!(sets.recv_timeout(Duration::from_millis(500)).is_err(), "nothing while git holds its lock");
    fs::remove_file(tree.root.join(".git/index.lock")).unwrap();
    let set = next(&sets);
    // An OS overflow or a late temp-root event's tree refresh can request a full rescan instead, which reads a.rs too.
    if set.full_rescan {
        eprintln!("outcome: a full rescan was requested: {set:?}");
    } else {
        eprintln!("outcome: the held path was named: {set:?}");
        assert_eq!(read_again(&set), ["a.rs"], "{set:?}");
    }
}

#[test]
fn a_new_folder_asks_for_a_full_rescan() {
    let tree = temp_tree("live-new-folder");
    let (_watcher, sets) = watch(&tree.root, QUICK);
    write(&tree.root, "pkg/lib.rs", "fn l() {}");
    let set = next(&sets);
    assert!(set.full_rescan, "files written before the folder's watch exist only to a rescan: {set:?}");
}

#[test]
fn a_removed_folder_asks_for_a_full_rescan() {
    let tree = temp_tree("live-removed-folder");
    write(&tree.root, "pkg/lib.rs", "fn l() {}");
    let (_watcher, sets) = watch(&tree.root, QUICK);
    fs::remove_dir_all(tree.root.join("pkg")).unwrap();
    let mut set = next(&sets);
    while !set.full_rescan {
        set = next(&sets);
    }
    assert!(set.full_rescan);
}

#[test]
fn a_stopped_watcher_emits_nothing_more() {
    let tree = temp_tree("live-stop");
    let (mut watcher, sets) = watch(&tree.root, QUICK);
    watcher.stop();
    write(&tree.root, "a.rs", "fn a() {}");
    assert!(sets.recv_timeout(Duration::from_millis(300)).is_err());
    assert!(!watcher.is_active());
}
