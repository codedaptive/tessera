use std::time::Instant;

use super::engine_test_support::{built, empty_sync_result, put};
use super::reextract::reextract;
use super::sync_run::SyncRun;
use crate::sync::{IndexOptions, IndexPhase, IndexProgress};

#[test]
fn files_are_replaced_in_order_counted_and_a_failed_one_is_reported() {
    let (root, store) = built("reextract", &[("a.rs", "pub fn a() {}\n"), ("b.rs", "pub fn b() {}\n")]);
    put(&root, "b.rs", "pub fn b() {}\npub fn b2() {}\n");
    put(&root, "broken.rs", "fn broken( {\n");
    let options = IndexOptions { files_per_batch: 2, threads: 2, ..IndexOptions::default() };
    let run =
        SyncRun { root: &root, store: &store, options: &options, indexed_at: 5, cancel: None, started: Instant::now() };
    let paths = ["b.rs".to_string(), "broken.rs".to_string()];
    let mut result = empty_sync_result(2);
    let mut reports: Vec<IndexProgress> = Vec::new();
    let written = reextract(&run, &paths, &mut result, &mut |p| reports.push(p.clone())).unwrap();
    assert_eq!(written, paths);
    assert_eq!(result.failed, ["broken.rs"]);
    assert_eq!((result.extraction.files_indexed, result.extraction.files_errored), (1, 1));
    assert!(result.nodes_removed >= 2, "b.rs's file and function nodes: {}", result.nodes_removed);
    let names: Vec<String> = store.nodes_by_file("b.rs").unwrap().into_iter().map(|n| n.name).collect();
    assert!(names.contains(&"b2".to_string()), "{names:?}");
    assert_eq!(store.file_by_path("b.rs").unwrap().unwrap().indexed_at, 5);
    let storing: Vec<usize> =
        reports.iter().filter(|p| p.phase == IndexPhase::Storing).map(|p| p.current).collect();
    assert_eq!(storing, [2], "one transaction for both files");
}
