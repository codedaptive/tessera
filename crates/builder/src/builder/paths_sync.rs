//! `PathsSync`: the answer to a named-path sync.

use serde::{Deserialize, Serialize};

use super::RefusedPath;

/// The `syncPaths` result: the accepted paths, root-relative with `/` separators, sorted and without repeats; the
/// refused ones in request order; and how many files the sync added, changed or removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathsSync {
    pub accepted: Vec<String>,
    pub refused: Vec<RefusedPath>,
    pub changed: usize,
}
