use super::owned_chunks::owned_chunks;
use ::shared::{EdgeKind, ReferenceKind, UnresolvedReference};

fn reference(path: &str, name: &str) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "source".into(),
        reference_name: name.into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 1,
        column: 1,
        file_path: Some(path.into()),
        language: None,
        candidates: None,
        row_id: None,
    }
}

fn names(chunks: &[Vec<UnresolvedReference>]) -> Vec<Vec<&str>> {
    chunks.iter().map(|chunk| chunk.iter().map(|r| r.reference_name.as_str()).collect()).collect()
}

#[test]
fn empty_batch_gives_no_chunks() {
    assert!(owned_chunks(&[], 2).is_empty());
}

#[test]
fn chunks_copy_the_batch_in_order_without_splitting_a_file() {
    let batch = [reference("a", "one"), reference("a", "two"), reference("b", "three"), reference("c", "four")];
    assert_eq!(names(&owned_chunks(&batch, 2)), [vec!["one", "two"], vec!["three", "four"]]);
    assert_eq!(names(&owned_chunks(&batch, 1)), [vec!["one", "two"], vec!["three"], vec!["four"]]);
}
