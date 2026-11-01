use super::search_reader::SearchReader;
use crate::shared::test_support::TempDir;
use crate::tools::search::corpus::corpus_test_support::node;
use crate::tools::search::corpus::SearchWriter;

#[test]
fn a_prefix_expands_to_every_term_it_starts_and_no_other() {
    let dir = TempDir::new("reader-expand");
    let db = dir.join("tessera.db");
    let mut writer = SearchWriter::open(&db).unwrap();
    // U+F0000 is private use (Co), a token character beyond U+FFFF.
    let nodes = [
        node("n1", "get", "a.ts"),
        node("n2", "getter", "a.ts"),
        node("n3", "gesture", "a.ts"),
        node("n4", "get\u{F0000}x", "a.ts"),
    ];
    writer.rebuild(&nodes).unwrap();
    let reader = SearchReader::open(&db).unwrap().unwrap();
    assert_eq!(
        reader.expand_prefix("get").unwrap(),
        ["get", "getter", "get\u{F0000}x"]
    );
    assert_eq!(reader.expand_prefix("ge").unwrap().len(), 4);
    assert!(reader.expand_prefix("gz").unwrap().is_empty());
}
