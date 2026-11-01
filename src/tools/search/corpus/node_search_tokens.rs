//! `node_search_tokens`: the tokens a node is posted under.

use crate::shared::Node;
use crate::tools::search::tokenize::fts_tokens;

/// The FTS5 `unicode61` tokens of the node's `nodes_fts` columns in the fork's order (`id`, `name`,
/// `qualified_name`, `docstring`, `signature`; a missing docstring or signature has none), concatenated. Each
/// column is tokenized on its own, as FTS5 does, so a token never runs across two columns and the count is FTS5's
/// row size. These go to the Kit as they are, so the Kit's own tokenizer is never used.
pub(super) fn node_search_tokens(node: &Node) -> Vec<String> {
    let columns = [
        node.id.as_str(),
        node.name.as_str(),
        node.qualified_name.as_str(),
        node.docstring.as_deref().unwrap_or(""),
        node.signature.as_deref().unwrap_or(""),
    ];
    columns
        .iter()
        .flat_map(|column| fts_tokens(column).into_iter().map(|token| token.text))
        .collect()
}
