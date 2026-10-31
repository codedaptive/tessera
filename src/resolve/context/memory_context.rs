//! `MemoryContext`: a `ResolutionContext` over an in-memory graph and in-memory files.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::shared::Node;

/// The in-memory implementation of `ResolutionContext`, for tests and for tools that already hold the graph. Build it
/// with `add_node`, `add_file` and `add_disk_file`. Directories are implied by file paths. It does not invent file
/// nodes: add a `NodeKind::File` node where one is wanted.
#[derive(Debug, Default)]
pub struct MemoryContext {
    pub(super) nodes: Vec<Node>,
    pub(super) by_id: HashMap<String, usize>,
    pub(super) by_name: HashMap<String, Vec<usize>>,
    pub(super) by_qualified_name: HashMap<String, Vec<usize>>,
    pub(super) by_file: HashMap<String, Vec<usize>>,
    pub(super) indexed: BTreeSet<String>,
    pub(super) disk: BTreeMap<String, String>,
}
