//! The nodes and references a framework extracts from one file.

use crate::resolve::types::UnresolvedRef;
use crate::shared::Node;

#[derive(Default)]
pub struct FrameworkExtractionResult {
    pub nodes: Vec<Node>,
    pub references: Vec<UnresolvedRef>,
}
