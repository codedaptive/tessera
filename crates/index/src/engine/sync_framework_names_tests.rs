use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use super::engine_test_support::{built, put};
use super::sync_framework_names::sync_framework_names;
use super::sync_run::SyncRun;
use ::store::Store;
use crate::IndexOptions;

// Vapor is detected from a listed Swift file importing it; no fixture has a Package.swift, which `detect_vapor`
// reads from disk whatever the list holds, so each answer shows which list detection was given.
const VAPOR: &str = "import Vapor\n";
const PLAIN: &str = "struct Plain {}\n";

/// `sync_framework_names` over `store` for a sync of `root`, cancelled when `cancel` is set.
fn names(
    root: &Path,
    store: &Store,
    cancel: Option<&AtomicBool>,
    scanned: Option<Vec<String>>,
    added: &[String],
    extracting: bool,
) -> Vec<String> {
    let options = IndexOptions::default();
    let run = SyncRun { root, store, options: &options, indexed_at: 2, cancel, started: Instant::now() };
    sync_framework_names(&run, scanned, added, extracting).unwrap()
}

#[test]
fn rit_a_named_sync_detects_from_a_stored_file() {
    let (root, store) = built("sync-frameworks-stored", &[("Sources/App.swift", VAPOR)]);
    assert_eq!(names(&root, &store, None, None, &[], true), ["vapor"]);
}

#[test]
fn rit_a_named_sync_detects_from_an_added_file() {
    let (root, store) = built("sync-frameworks-added", &[("Sources/Old.swift", PLAIN)]);
    put(&root, "Sources/New.swift", VAPOR);
    assert_eq!(names(&root, &store, None, None, &["Sources/New.swift".into()], true), ["vapor"]);
}

#[test]
fn rit_a_whole_tree_sync_detects_from_the_scanned_paths() {
    let (root, store) = built("sync-frameworks-scanned", &[("Sources/Old.swift", PLAIN)]);
    put(&root, "Sources/Other.swift", VAPOR);
    assert_eq!(names(&root, &store, None, Some(vec!["Sources/Other.swift".into()]), &[], true), ["vapor"]);
}

#[test]
fn rit_a_file_in_no_list_is_not_read() {
    let (root, store) = built("sync-frameworks-unlisted", &[("Sources/Old.swift", PLAIN)]);
    put(&root, "Sources/Stray.swift", VAPOR);
    assert!(names(&root, &store, None, None, &[], true).is_empty());
}

#[test]
fn a_cancelled_sync_detects_nothing() {
    let (root, store) = built("sync-frameworks-cancelled", &[("Sources/App.swift", VAPOR)]);
    let cancel = AtomicBool::new(true);
    assert!(names(&root, &store, Some(&cancel), None, &[], true).is_empty());
}

#[test]
fn a_sync_extracting_nothing_detects_nothing() {
    let (root, store) = built("sync-frameworks-idle", &[("Sources/App.swift", VAPOR)]);
    assert!(names(&root, &store, None, None, &[], false).is_empty());
}
