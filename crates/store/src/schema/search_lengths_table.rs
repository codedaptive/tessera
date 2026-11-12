//! `search_lengths_table`: the `search_lengths` table.

use persistence_kit::{ColumnDeclaration as Col, TableDeclaration};

/// One row per live node, keyed by its id: `length` is how many FTS5 `unicode61` tokens the node's search columns
/// hold, repeats included (`node_search_tokens(node).len()`), the node's BM25 document length. `file_path` is the
/// node's, so a file's rows are deleted with it and a layer's shadowed files can be counted out.
pub(super) fn search_lengths_table() -> TableDeclaration {
    TableDeclaration::new(
        "search_lengths",
        vec![Col::text("node_id"), Col::text("file_path"), Col::int("length")],
        vec!["node_id".into()],
    )
}
