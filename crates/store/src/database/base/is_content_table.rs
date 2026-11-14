//! `is_content_table`: whether a table holds the rows the content revision follows.

/// True for `nodes`, `edges`, `unresolved_refs`, `files`, the BM25 count tables `search_lengths` and
/// `search_terms`, and an overlay's `path_tombstones`, `edge_overrides` and `reference_overrides`: rows written to or
/// removed from them change what the index says (a `files` update or upsert only outside its stat columns,
/// `is_file_stat_column`), so the writer open's count backfill moves the content revision as a node write does, and a
/// tombstone or override moves it because it changes what a stack over the overlay answers. A full index never writes
/// the three overlay tables. `project_metadata` and every other table are not content.
pub(in crate::database) fn is_content_table(table: &str) -> bool {
    matches!(
        table,
        "nodes"
            | "edges"
            | "unresolved_refs"
            | "files"
            | "search_lengths"
            | "search_terms"
            | "path_tombstones"
            | "edge_overrides"
            | "reference_overrides"
    )
}
