//! One candidate file and the evidence that earns its source allocation.
use crate::shared::Node;
use crate::tools::explore::diagnostics::ExploreCandidateMeta;
#[derive(Clone)]
pub(crate) struct ExploreFileGroup {
    pub path: String,
    pub nodes: Vec<Node>,
    pub meta: ExploreCandidateMeta,
}
