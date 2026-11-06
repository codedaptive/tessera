//! `GraphQueryManager`: the graph-level queries built on the traversals (the fork's queries.ts).

use crate::tools::graph::reader::GraphReader;
use crate::tools::graph::traversal::GraphTraverser;

/// Context, file dependencies, qualified-name search, module structure, cycles, metrics and filtered subgraphs,
/// each in its own file of this folder, reading through `reader`.
#[derive(Clone, Copy)]
pub struct GraphQueryManager<'a> {
    pub(super) reader: &'a dyn GraphReader,
    pub(super) traverser: GraphTraverser<'a>,
}
