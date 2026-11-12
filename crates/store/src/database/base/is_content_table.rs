//! `is_content_table`: whether a table holds the rows the content revision follows.

/// True for `nodes`, `edges`, `unresolved_refs`, `files`, and the BM25 count tables `search_lengths` and
/// `search_terms`: rows written to or removed from them change what the index says (a `files` update or upsert only
/// outside its stat columns, `is_file_stat_column`), so the writer open's count backfill moves the content revision
/// as a node write does. `project_metadata` and every other table are not content.
pub(in crate::database) fn is_content_table(table: &str) -> bool {
    matches!(
        table,
        "nodes" | "edges" | "unresolved_refs" | "files" | "search_lengths" | "search_terms"
    )
}
