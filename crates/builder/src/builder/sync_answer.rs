//! `SyncAnswer`: a sync's `SyncResult` as the builder's `sync` reply carries it.

use serde::{Deserialize, Serialize};

use super::BuildAnswer;

/// What a sync did, on the wire: `SyncResult`'s flags, counts, path lists (`failed` sorted, `added` and `modified` in
/// candidate order) and warnings field for field, its re-extraction as a `BuildAnswer`. Built only by
/// `From<&SyncResult>`, so the index types need no serde.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncAnswer {
    pub success: bool,
    pub cancelled: bool,
    pub files_checked: usize,
    pub added: Vec<String>,
    pub modified: Vec<String>,
    pub removed: Vec<String>,
    pub unchanged: usize,
    pub failed: Vec<String>,
    pub nodes_removed: usize,
    pub edges_reattached: usize,
    pub references_resurrected: usize,
    pub extraction: BuildAnswer,
    pub warnings: Vec<String>,
}
