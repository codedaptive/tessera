//! Collected callers/callees and their list annotations (src/mcp/tools.ts, fork 4fdda779).

use crate::shared::Node;
use std::collections::{HashMap, HashSet};

/// One definition group's neighbours in first-appearance order, with first-row labels and recursion.
#[derive(Default)]
pub(crate) struct NeighbourRows {
    pub nodes: Vec<Node>,
    pub labels: HashMap<String, String>,
    pub locations: HashMap<String, String>,
    pub recursive: HashSet<String>,
}
