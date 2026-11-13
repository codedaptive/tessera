//! `WalkHit`: one node a blast walk reached.

use tool_support::queries_shared::BlastNode;

/// A node one walk reached (the fork's `Hit`, blast.ts:262-267): its id, the node when the index holds it
/// (`None` for a dangling edge endpoint), the kind of the edge it was reached by, and the depth.
#[derive(Debug, Clone)]
pub(crate) struct WalkHit {
    pub(crate) node: Option<BlastNode>,
    pub(crate) id: String,
    pub(crate) relation: String,
    pub(crate) depth: u32,
}
