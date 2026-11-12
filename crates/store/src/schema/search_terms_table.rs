//! `search_terms_table`: the `search_terms` table.

use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

/// One row per distinct token of a live node, keyed by `(node_id, term)`: the rows a term's or a prefix's document
/// frequency counts. `file_path` is the node's, as in `search_lengths`.
pub(super) fn search_terms_table() -> TableDeclaration {
    TableDeclaration::new(
        "search_terms",
        vec![Col::text("node_id"), Col::text("term"), Col::text("file_path")],
        vec!["node_id".into(), "term".into()],
    )
}
