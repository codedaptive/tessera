//! `like_gate_rejects`: the LIKE preflight gate (queries.ts:2234-2240), before any LIMIT is bound.

use super::node_catalog::NodeCatalog;

/// Only an ASCII alphanumeric word absent from both name lists is ruled out without SQL.
pub(crate) fn like_gate_rejects(catalog: &NodeCatalog, text: &str) -> bool {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return false;
    }
    let word = text.to_ascii_lowercase();
    !catalog.lowered_names_joined.contains(&word) && !catalog.qualified_runs_joined.contains(&word)
}
