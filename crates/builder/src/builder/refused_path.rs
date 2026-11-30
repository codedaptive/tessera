//! `RefusedPath`: one path a named-path sync refused, with its reason. Lead allowance (sync-sync-paths): no sibling
//! test; its wire shape is proven with `PathsSync`'s in `paths_sync_tests.rs`.

use serde::{Deserialize, Serialize};

use super::RefusalReason;

/// A refused path as the request spelled it, and why it was refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefusedPath {
    pub path: String,
    pub reason: RefusalReason,
}
