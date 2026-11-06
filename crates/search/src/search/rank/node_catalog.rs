//! `NodeCatalog`: the store's node catalog held in memory for the searches that are not full-text.

use std::collections::{HashMap, BTreeMap};

use crate::store::CatalogNode;

/// Every node's catalog columns (`Store::node_catalog_after`) in row order, and the lookups the fork's SQL answers
/// from its indexes: by exact name (`idx_nodes_name`), by ASCII-lowercased name (`idx_nodes_lower_name`), the distinct
/// names in byte order (what `SELECT DISTINCT name` reads off `idx_nodes_name`), and the lowercased, newline-joined
/// lists the fork's gates search with `includes` (`fuzzyNames`, `loweredNodePaths`, `readQualifiedNameRuns`).
///
/// LIKE, fuzzy, filter-only and the exact-name supplement read it, and FTS hits take their row order from it (their
/// columns come from the store's nodes). `Default` is empty and never loaded; `refresh` loads it and reloads it
/// whenever `Store::revision` has moved.
#[derive(Debug, Clone, Default)]
pub struct NodeCatalog {
    /// The `Store::revision` the rows were read at; `None` before the first load.
    pub(super) revision: Option<u64>,
    /// The nodes in row order.
    pub(super) rows: Vec<CatalogNode>,
    /// Node id to its place in `rows`.
    pub(super) by_id: HashMap<String, usize>,
    /// Name to the places of its nodes in `rows`, ascending.
    pub(super) by_name: HashMap<String, Vec<usize>>,
    /// ASCII-lowercased name (SQLite's `lower()`) to the places of its nodes in `rows`, ascending.
    pub(super) by_lower_name: HashMap<String, Vec<usize>>,
    /// The distinct names, in byte order.
    pub(super) names: Vec<String>,
    /// `names` lowercased (JavaScript's `toLowerCase`), same order.
    pub(super) lowered_names: Vec<String>,
    /// `lowered_names`, each followed by a newline.
    pub(super) lowered_names_joined: String,
    /// The distinct file paths, lowercased, each followed by a newline.
    pub(super) lowered_paths_joined: String,
    /// The distinct runs of `[a-z0-9]` in the lowercased qualified names, newline-joined.
    pub(super) qualified_runs_joined: String,
    /// Live identifier segments, in vocabulary primary-key order, replaced with the catalog's revision.
    pub(super) live_segments: BTreeMap<String, Vec<String>>,
}
