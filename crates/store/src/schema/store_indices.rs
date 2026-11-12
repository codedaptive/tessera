//! `store_indices`: the indexes on the store's tables.

use persistence_kit::IndexDeclaration;

/// The indexes every query class of the store seeks on (design note, section 3). PersistenceKit indexes plain
/// columns only, so each of the fork's partial and expression indexes becomes a composite index with the equality
/// terms first (`status`, then `reference_kind` or `module_parked`), over the store-written columns `name_lower`,
/// `member_tail` and `module_parked`.
pub(super) fn store_indices() -> Vec<IndexDeclaration> {
    let index = |name: &str, table: &str, columns: &[&str]| {
        IndexDeclaration::new(name, table, columns.iter().map(|c| c.to_string()).collect())
    };
    vec![
        index(
            "idx_nodes_name",
            "nodes",
            &["name", "file_path", "start_line", "id"],
        ),
        index("idx_nodes_qualified_name", "nodes", &["qualified_name"]),
        index("idx_nodes_name_lower", "nodes", &["name_lower"]),
        index("idx_nodes_file", "nodes", &["file_path", "start_line"]),
        index(
            "idx_nodes_kind",
            "nodes",
            &["kind", "file_path", "start_line", "id"],
        ),
        index("idx_nodes_language", "nodes", &["language"]),
        index("idx_edges_source_kind", "edges", &["source", "kind"]),
        index("idx_edges_target_kind", "edges", &["target", "kind"]),
        index("idx_edges_kind", "edges", &["kind"]),
        index("idx_edges_provenance", "edges", &["provenance"]),
        index("idx_files_language", "files", &["language"]),
        index("idx_files_indexed_at", "files", &["indexed_at"]),
        index("idx_files_generated", "files", &["generated", "path"]),
        index(
            "idx_unresolved_status_id",
            "unresolved_refs",
            &["status", "id"],
        ),
        index(
            "idx_unresolved_from_name",
            "unresolved_refs",
            &["from_node_id", "reference_name"],
        ),
        index(
            "idx_unresolved_name",
            "unresolved_refs",
            &["reference_name"],
        ),
        index(
            "idx_unresolved_file_path",
            "unresolved_refs",
            &["file_path"],
        ),
        index(
            "idx_unresolved_file_status_id",
            "unresolved_refs",
            &["file_path", "status", "id"],
        ),
        index(
            "idx_unresolved_status_tail",
            "unresolved_refs",
            &["status", "name_tail"],
        ),
        index(
            "idx_unresolved_status_kind_tail",
            "unresolved_refs",
            &["status", "reference_kind", "name_tail"],
        ),
        index(
            "idx_unresolved_status_kind_name",
            "unresolved_refs",
            &["status", "reference_kind", "reference_name"],
        ),
        index(
            "idx_unresolved_module_name",
            "unresolved_refs",
            &["status", "module_parked", "reference_name"],
        ),
        index(
            "idx_unresolved_module_member",
            "unresolved_refs",
            &["status", "module_parked", "member_tail"],
        ),
        index("idx_search_lengths_file", "search_lengths", &["file_path"]),
        index("idx_search_terms_term", "search_terms", &["term", "file_path"]),
        index("idx_search_terms_file", "search_terms", &["file_path"]),
    ]
}
