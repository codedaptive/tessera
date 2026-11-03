use std::collections::HashMap;

use crate::sync::git::fake_git::temp_dir;
use crate::sync::{FileWatcher, WatchOptions, WatchProbe};

#[test]
fn a_started_watcher_hands_out_the_scope_it_filters_by() {
    let root = temp_dir("watcher-scope");
    std::fs::write(root.join(".gitignore"), "gen/\n").unwrap();
    let probe = WatchProbe { env: Some(HashMap::new()), is_wsl: Some(false) };
    let watcher = FileWatcher::start(&root, WatchOptions { probe, ..WatchOptions::default() }, |_| {}).unwrap();
    let scope = watcher.scope().expect("published at start");
    assert!(scope.ignores("gen/a.rs"));
    assert!(!scope.ignores("src/a.rs"));
}
