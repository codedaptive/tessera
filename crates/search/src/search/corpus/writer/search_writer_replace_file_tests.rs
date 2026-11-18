use super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use crate::search::corpus::corpus_test_support::docs_of;
use crate::search::corpus::corpus_test_support::kit_document_count;
use crate::search::corpus::corpus_test_support::kit_hits;
use crate::search::corpus::corpus_test_support::meta_of;
use crate::search::corpus::corpus_test_support::node;

#[test]
fn zut_replace_holds_last_duplicate_in_first_id_order_without_handles() {
    use super::batch_op::BatchOp;
    use crate::search::corpus::search_meta::SearchMeta;
    let mut writer = SearchWriter {
        sidecar: "unused".into(), handles: None,
        batch: Some(SearchMeta::default()), begin_meta: Some(SearchMeta::default()), pending: Vec::new(),
    };
    writer.replace_file("a.ts", &[node("n1", "first", "a.ts"), node("n2", "second", "a.ts"), node("n1", "last", "a.ts")]).unwrap();
    assert!(writer.handles.is_none());
    assert_eq!(writer.pending.len(), 1);
    let BatchOp::Replace { path, nodes } = &writer.pending[0] else { panic!("expected replace") };
    assert_eq!(path, "a.ts");
    assert_eq!(nodes.len(), 2);
    assert_eq!((nodes[0].id.as_str(), nodes[0].name.as_str()), ("n1", "last"));
    assert_eq!((nodes[1].id.as_str(), nodes[1].name.as_str()), ("n2", "second"));
}

#[test]
fn zut_replace_outside_batch_is_refused_without_pending() {
    let mut writer = SearchWriter { sidecar: "unused".into(), handles: None, batch: None, begin_meta: None, pending: Vec::new() };
    assert_eq!(writer.replace_file("a.ts", &[node("n1", "x", "a.ts")]).unwrap_err(), "search sidecar: replace_file outside begin/commit");
    assert!(writer.pending.is_empty());
    assert!(writer.handles.is_none());
}

fn row(id: &str, file: &str, length: i64, tier: i64) -> (String, String, i64, i64) {
    (id.to_string(), file.to_string(), length, tier)
}

#[test]
fn replace_retires_the_files_old_nodes_and_posts_the_new_ones_in_the_delta() {
    let dir = TempDir::new("writer-replace");
    let mut writer = SearchWriter::open(&dir.join("tessera.db")).unwrap();
    writer
        .rebuild(&[node("n1", "old", "a.ts"), node("n2", "other", "b.ts")])
        .unwrap();
    writer.begin().unwrap();
    writer
        .replace_file("a.ts", &[node("n3", "new", "a.ts")])
        .unwrap();
    writer.commit().unwrap();
    assert_eq!(
        docs_of(&writer.sidecar),
        [
            row("n1", "a.ts", 5, 2),
            row("n2", "b.ts", 5, 0),
            row("n3", "a.ts", 5, 1)
        ]
    );
    let meta = meta_of(&writer.sidecar).unwrap();
    assert_eq!(
        (meta.documents, meta.total_tokens, meta.delta_generation),
        (2, 10, 2)
    );
    assert_eq!(
        kit_hits(&dir.join("tessera-search-delta.db"), "new"),
        ["n3"]
    );
    assert_eq!(kit_document_count(&dir.join("tessera-search-delta.db")), 1);
}

#[test]
fn replacing_twice_removes_the_first_delta_posting_and_a_moved_node_leaves_its_old_file() {
    let dir = TempDir::new("writer-replace-twice");
    let mut writer = SearchWriter::open(&dir.join("tessera.db")).unwrap();
    writer.rebuild(&[node("n1", "moving", "a.ts")]).unwrap();
    writer.begin().unwrap();
    writer
        .replace_file("b.ts", &[node("n2", "first", "b.ts")])
        .unwrap();
    writer
        .replace_file("b.ts", &[node("n1", "moved", "b.ts")])
        .unwrap();
    writer.commit().unwrap();
    assert!(kit_hits(&dir.join("tessera-search-delta.db"), "first").is_empty());
    assert_eq!(kit_document_count(&dir.join("tessera-search-delta.db")), 1);
    assert_eq!(
        docs_of(&writer.sidecar),
        [row("n1", "b.ts", 5, 1), row("n2", "b.ts", 5, 2)]
    );
    assert_eq!(meta_of(&writer.sidecar).unwrap().documents, 1);
}

#[test]
fn outside_a_batch_replace_is_refused() {
    let dir = TempDir::new("writer-replace-no-batch");
    let mut writer = SearchWriter::open(&dir.join("tessera.db")).unwrap();
    let err = writer
        .replace_file("a.ts", &[node("n1", "x", "a.ts")])
        .unwrap_err();
    assert!(err.contains("outside begin/commit"), "{err}");
}
