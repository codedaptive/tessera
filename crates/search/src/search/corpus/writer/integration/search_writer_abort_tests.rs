use super::super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use crate::search::corpus::corpus_test_support::docs_of;
use crate::search::corpus::corpus_test_support::kit_hits;
use crate::search::corpus::corpus_test_support::node;

#[test]
fn zit_an_aborted_batch_keeps_nothing_and_ends_the_batch() {
    let dir = TempDir::new("writer-abort");
    let mut writer = SearchWriter::open(&dir.join("tessera.db")).unwrap();
    writer.begin().unwrap();
    writer
        .replace_file("a.ts", &[node("n1", "dropped", "a.ts")])
        .unwrap();
    writer.abort_batch();
    assert!(writer.batch.is_none());
    assert!(docs_of(&writer.sidecar).is_empty());
    assert!(kit_hits(&dir.join("tessera-search-delta.db"), "dropped").is_empty());
    assert!(writer.remove_file("a.ts").is_err(), "the batch is over");
    // Both connections are free again: a new batch commits.
    writer.begin().unwrap();
    writer
        .replace_file("a.ts", &[node("n1", "kept", "a.ts")])
        .unwrap();
    writer.commit().unwrap();
    assert_eq!(docs_of(&writer.sidecar).len(), 1);
}

#[test]
fn zit_aborting_with_no_batch_does_nothing() {
    let dir = TempDir::new("writer-abort-none");
    let mut writer = SearchWriter::open(&dir.join("tessera.db")).unwrap();
    writer.abort_batch();
    writer.begin().unwrap();
    writer.commit().unwrap();
}
