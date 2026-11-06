//! One candidate file and the evidence that earns its source allocation.
use ::shared::Node;
use crate::explore::diagnostics::ExploreCandidateMeta;
#[derive(Clone)]
pub(crate) struct ExploreFileGroup {
    pub path: String,
    pub nodes: Vec<Node>,
    pub meta: ExploreCandidateMeta,
}
