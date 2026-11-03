use crate::shared::Language;
use crate::tools::project::test_project::TestProject;

use super::read_status_facts::read_status_facts;

#[test]
fn reads_the_counts_by_name_the_size_and_the_latest_indexing() {
    let files = [
        ("src/a.rs", Language::Rust, 3),
        ("src/b.rs", Language::Rust, 2),
        ("tool.py", Language::Python, 1),
    ];
    let project = TestProject::new("status-facts", &files, true);
    let facts = read_status_facts(&project.open()).unwrap();
    assert_eq!((facts.files, facts.nodes, facts.edges), (3, 6, 0));
    assert!(facts.db_bytes > 0);
    assert_eq!(facts.last_indexed_ms, Some(1_000));
    assert_eq!(facts.changes, None);
    assert!(facts.search_sidecar);
    assert_eq!(facts.pending_references, 0);
    assert_eq!(
        facts.nodes_by_kind,
        [("file".to_string(), 3), ("function".to_string(), 3)]
    );
    assert_eq!(
        facts.files_by_language,
        [("python".to_string(), 1), ("rust".to_string(), 2)]
    );
}

#[test]
fn an_empty_index_has_no_latest_time_and_no_sidecar_says_so() {
    let project = TestProject::new("status-facts-empty", &[], false);
    let facts = read_status_facts(&project.open()).unwrap();
    assert_eq!((facts.files, facts.last_indexed_ms), (0, None));
    assert!(!facts.search_sidecar);
    assert!(facts.nodes_by_kind.is_empty() && facts.files_by_language.is_empty());
}
