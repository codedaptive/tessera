//! One node of a flow, with the recorded edge into it from the preceding step.
use ::shared::Edge;
use ::shared::Node;
#[derive(Clone, Debug)]
pub(crate) struct FlowStep {
    pub node: Node,
    pub edge: Option<Edge>,
}
