//! What the main visitor does with a node after a declaration handler returns.

use super::WalkedSyntaxIds;

pub(crate) enum DispatchOutcome {
    /// Visit the node's named children with the main visitor.
    ContinueChildren,
    /// The handler walked everything it owns: no child walk and no capture scan.
    Stop,
    /// One capture-only scan of the node that skips the supplied executed roots, then no child walk.
    StopAfterCapture { walked: WalkedSyntaxIds },
}
