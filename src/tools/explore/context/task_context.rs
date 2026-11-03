//! Structured context, independent of persistence and transport.
use super::{CodeBlock, ContextStats};
use crate::shared::Node;
use crate::tools::graph::traversal::Subgraph;
#[derive(Clone, Debug)]
pub struct TaskContext {
    pub query: String,
    pub subgraph: Subgraph,
    pub entry_points: Vec<Node>,
    pub code_blocks: Vec<CodeBlock>,
    pub related_files: Vec<String>,
    pub summary: String,
    pub stats: ContextStats,
}
