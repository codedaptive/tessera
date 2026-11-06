use super::open_writer_handles::open_writer_handles;
use crate::shared::test_support::TempDir;
use crate::tools::search::corpus::corpus_test_support::kit_hits;

#[test]
fn reopening_keeps_what_the_delta_holds() {
    let dir = TempDir::new("writer-handles-reopen");
    let sidecar = dir.join("tessera-search.db");
    let handles = open_writer_handles(&sidecar).unwrap();
    handles
        .delta
        .index("n1", &["word".to_string()], "")
        .unwrap();
    drop(handles);
    let handles = open_writer_handles(&sidecar).unwrap();
    assert_eq!(handles.delta.document_count(), 1);
    assert_eq!(
        kit_hits(&dir.join("tessera-search-delta.db"), "word"),
        ["n1"]
    );
}
