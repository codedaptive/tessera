use super::check_search::check_search;
use super::search_test_support::store_with;
use super::{RecordingSearchSink, SinkCall};

fn rebuilt(sink: &RecordingSearchSink) -> bool {
    sink.calls.iter().any(|call| matches!(call, SinkCall::Rebuild { .. }))
}

#[test]
fn rit_a_stamp_that_matches_the_stores_revision_leaves_the_sidecar_as_it_is() {
    let (_dir, store) = store_with("check-search-match", &[("a.rs", "pub fn a() {}\n")]);
    let mut sink = RecordingSearchSink { stamp: Some(store.revision().unwrap()), ..RecordingSearchSink::default() };
    assert_eq!(check_search(&store, &mut sink, false), None);
    assert!(sink.calls.is_empty(), "{:?}", sink.calls);
}

#[test]
fn rit_a_stamp_that_differs_from_the_stores_revision_rebuilds_and_stamps_it() {
    let (_dir, store) = store_with("check-search-mismatch", &[("a.rs", "pub fn a() {}\n")]);
    let revision = store.revision().unwrap();
    let mut sink = RecordingSearchSink { stamp: Some(revision.wrapping_sub(1)), ..RecordingSearchSink::default() };
    assert_eq!(check_search(&store, &mut sink, false), None);
    assert!(rebuilt(&sink), "{:?}", sink.calls);
    assert_eq!(sink.stamp, Some(revision));
}

#[test]
fn rit_a_new_sidecar_is_rebuilt_whatever_it_answers() {
    let (_dir, store) = store_with("check-search-new", &[("a.rs", "pub fn a() {}\n")]);
    let mut sink = RecordingSearchSink::default();
    assert_eq!(check_search(&store, &mut sink, true), None);
    assert!(rebuilt(&sink), "{:?}", sink.calls);
}

#[test]
fn rit_a_sidecar_that_keeps_no_stamp_is_left_as_it_is() {
    let (_dir, store) = store_with("check-search-no-stamp", &[("a.rs", "pub fn a() {}\n")]);
    let mut sink = RecordingSearchSink::default();
    assert_eq!(check_search(&store, &mut sink, false), None);
    assert!(sink.calls.is_empty(), "{:?}", sink.calls);
}

#[test]
fn a_stamp_that_cannot_be_read_is_a_warning() {
    let (_dir, store) = store_with("check-search-unread", &[("a.rs", "pub fn a() {}\n")]);
    let mut sink = RecordingSearchSink { failing: true, ..RecordingSearchSink::default() };
    let warning = check_search(&store, &mut sink, false).unwrap();
    assert!(warning.starts_with("search sidecar: reading its stamp failed"), "{warning}");
    assert!(sink.calls.is_empty());
}
