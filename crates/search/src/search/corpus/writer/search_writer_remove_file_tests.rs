use super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use crate::search::corpus::corpus_test_support::docs_of;
use crate::search::corpus::corpus_test_support::meta_of;
use crate::search::corpus::corpus_test_support::node;

#[test]
fn zut_remove_holds_one_operation_without_handles() {
    use super::batch_op::BatchOp;
    use crate::search::corpus::search_meta::SearchMeta;
    let mut writer = SearchWriter {
        sidecar: "unused".into(), handles: None,
        batch: Some(SearchMeta::default()), begin_meta: Some(SearchMeta::default()), pending: Vec::new(),
    };
    writer.remove_file("a.ts").unwrap();
    assert!(writer.handles.is_none());
    assert_eq!(writer.pending.len(), 1);
    let BatchOp::Remove { path } = &writer.pending[0] else { panic!("expected remove") };
    assert_eq!(path, "a.ts");
}

#[test]
fn zut_remove_outside_batch_is_refused_without_pending() {
    let mut writer = SearchWriter { sidecar: "unused".into(), handles: None, batch: None, begin_meta: None, pending: Vec::new() };
    assert_eq!(writer.remove_file("a.ts").unwrap_err(), "search sidecar: remove_file outside begin/commit");
    assert!(writer.pending.is_empty());
    assert!(writer.handles.is_none());
}

#[test]
fn removing_a_file_retires_its_nodes_and_their_tokens() {
    let dir = TempDir::new("writer-remove");
    let mut writer = SearchWriter::open(&dir.join("tessera.db")).unwrap();
    writer
        .rebuild(&[node("n1", "a", "a.ts"), node("n2", "b", "b.ts")])
        .unwrap();
    writer.begin().unwrap();
    writer.remove_file("a.ts").unwrap();
    writer.remove_file("never-indexed.ts").unwrap();
    writer.commit().unwrap();
    let tiers: Vec<i64> = docs_of(&writer.sidecar).iter().map(|d| d.3).collect();
    assert_eq!(tiers, [2, 0]);
    let meta = meta_of(&writer.sidecar).unwrap();
    assert_eq!((meta.documents, meta.total_tokens), (1, 5));
}

#[test]
fn outside_a_batch_remove_is_refused() {
    let dir = TempDir::new("writer-remove-no-batch");
    let mut writer = SearchWriter::open(&dir.join("tessera.db")).unwrap();
    assert!(writer.remove_file("a.ts").is_err());
}
