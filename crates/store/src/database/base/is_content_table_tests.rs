//! `is_content_table`: the index tables and `files` are content; metadata and other tables are not.

use crate::database::base::is_content_table::is_content_table;

#[test]
fn the_index_tables_and_files_are_content() {
    for table in ["nodes", "edges", "unresolved_refs", "files"] {
        assert!(is_content_table(table), "{table}");
    }
}

#[test]
fn bm25_count_tables_are_content() {
    assert!(is_content_table("search_lengths"));
    assert!(is_content_table("search_terms"));
}

#[test]
fn metadata_and_other_tables_are_not_content() {
    for table in ["project_metadata", "nodes_fts", "schema_versions", ""] {
        assert!(!is_content_table(table), "{table}");
    }
}
