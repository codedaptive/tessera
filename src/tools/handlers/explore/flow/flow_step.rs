//! One node of a flow, with the recorded edge into it from the preceding step.
use crate::shared::{Edge, Node};
#[derive(Clone, Debug)]
pub(crate) struct FlowStep {
    pub node: Node,
    pub edge: Option<Edge>,
}
