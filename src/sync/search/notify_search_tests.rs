use super::notify_search::notify_search;
use super::search_test_support::store_with;
use super::{RecordingSearchSink, SinkCall};

#[test]
fn a_batch_replaces_with_the_stored_nodes_then_removes_then_commits() {
    let (_dir, store) = store_with("notify-batch", &[("a.rs", "pub fn a() {}\n")]);
    let ids: Vec<String> = store.nodes_by_file("a.rs").unwrap().into_iter().map(|n| n.id).collect();
    let mut sink = RecordingSearchSink::default();
    let warning = notify_search(&store, &mut sink, &["a.rs".into()], &["gone.rs".into()]);
    assert_eq!(warning, None);
    assert_eq!(
        sink.calls,
        vec![
            SinkCall::Begin,
            SinkCall::ReplaceFile { path: "a.rs".into(), node_ids: ids },
            SinkCall::RemoveFile { path: "gone.rs".into() },
            SinkCall::Commit,
        ]
    );
}

#[test]
fn nothing_changed_calls_nothing() {
    let (_dir, store) = store_with("notify-nothing", &[]);
    let mut sink = RecordingSearchSink::default();
    assert_eq!(notify_search(&store, &mut sink, &[], &[]), None);
    assert!(sink.calls.is_empty());
}

#[test]
fn the_first_failure_ends_the_batch_without_commit() {
    let (_dir, store) = store_with("notify-fails", &[("a.rs", "pub fn a() {}\n")]);
    let mut sink = RecordingSearchSink { failing: true, ..RecordingSearchSink::default() };
    let warning = notify_search(&store, &mut sink, &["a.rs".into()], &[]).unwrap();
    assert!(warning.starts_with("search sidecar: begin failed"), "{warning}");
    assert_eq!(sink.calls, vec![SinkCall::Begin]);
}
