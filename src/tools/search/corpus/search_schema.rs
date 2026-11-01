//! `search_schema`: the sidecar's own tables as a PersistenceKit `SchemaDeclaration`.

use persistence_kit::{
    ColumnDeclaration as Col, IndexDeclaration, Migration, SchemaDeclaration, SchemaOperation,
    TableDeclaration,
};

use super::search_kit_id::SEARCH_KIT_ID;
use super::search_schema_version::SEARCH_SCHEMA_VERSION;

/// The declaration the writer passes to `Storage::open`. Every column is `Int` or `Text`, so a reader that never
/// calls `open` decodes every row exactly (as `Store::open_reader` relies on for the store):
/// - `search_terms(term)`: every token ever posted, for prefix expansion (the Kit has no vocabulary read). Rebuild
///   replaces it; a sync only adds, and a stale term is harmless (it matches no posting);
/// - `search_docs(node_id, file_path, length, tier)`: one row per node posted since the last rebuild, live or
///   retired (`DocTier`); what a file's re-sync must retire, and the length the corpus totals subtract;
/// - `search_meta`: one row (`id` 1), the corpus totals, the tier generations and the store revision stamped
///   (`SearchMeta`). `store_revision` is nullable and came with format 2: the migration from 1 adds it (the Kit skips
///   a column already there, so a fresh file, created at the latest layout, is unchanged by it).
pub(super) fn search_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        SEARCH_KIT_ID,
        SEARCH_SCHEMA_VERSION,
        vec![terms_table(), docs_table(), meta_table()],
    )
    .with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![SchemaOperation::AddColumn {
            table: "search_meta".into(),
            column: store_revision_column(),
        }],
    }])
    .with_indices(vec![
        IndexDeclaration::new(
            "idx_search_docs_file",
            "search_docs",
            vec!["file_path".into()],
        ),
        IndexDeclaration::new("idx_search_docs_tier", "search_docs", vec!["tier".into()]),
    ])
}

fn terms_table() -> TableDeclaration {
    TableDeclaration::new("search_terms", vec![Col::text("term")], vec!["term".into()])
}

fn docs_table() -> TableDeclaration {
    TableDeclaration::new(
        "search_docs",
        vec![
            Col::text("node_id"),
            Col::text("file_path"),
            Col::int("length"),
            Col::int("tier"),
        ],
        vec!["node_id".into()],
    )
}

fn meta_table() -> TableDeclaration {
    TableDeclaration::new(
        "search_meta",
        vec![
            Col::int("id"),
            Col::int("documents"),
            Col::int("total_tokens"),
            Col::int("base_generation"),
            Col::int("delta_generation"),
            Col::int("delta_pads"),
            store_revision_column(),
        ],
        vec!["id".into()],
    )
}

fn store_revision_column() -> Col {
    Col::int("store_revision").nullable()
}
