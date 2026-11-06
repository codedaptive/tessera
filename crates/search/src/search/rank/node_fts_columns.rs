//! The node's FTS5 columns in the shared scorer/probe order: id, name, qualified name, docstring, signature.

use crate::shared::Node;
use crate::tools::search::tokenize::{fts_tokens, FtsToken};

pub(crate) fn node_fts_columns(node: &Node) -> Vec<Vec<FtsToken>> {
    [
        node.id.as_str(),
        node.name.as_str(),
        node.qualified_name.as_str(),
        node.docstring.as_deref().unwrap_or(""),
        node.signature.as_deref().unwrap_or(""),
    ]
    .iter()
    .map(|column| fts_tokens(column))
    .collect()
}
