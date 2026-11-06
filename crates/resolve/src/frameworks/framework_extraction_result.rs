//! The nodes and references a framework extracts from one file.

use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

#[derive(Default)]
pub struct FrameworkExtractionResult {
    pub nodes: Vec<Node>,
    pub references: Vec<UnresolvedRef>,
}
