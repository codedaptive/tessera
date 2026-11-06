//! `IndexHealth`: indexed files whose symbols are missing although their content hash is current.

use serde::{Deserialize, Serialize};

/// Files a hash comparison alone calls "up to date" but whose symbols are missing. Paths are project-relative and
/// sorted.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexHealth {
    /// Files `sync` re-indexes: stored while their grammar could not load, or stored with no nodes and no recorded
    /// reason.
    pub needs_reindex: Vec<String>,
    /// Files with a recorded parse error and no symbols from it. They stay this way until the file (or the parser)
    /// changes.
    pub parse_errors: Vec<String>,
}
