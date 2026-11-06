//! `CallSiteDirection`: the directions of the fork's `getCallSites` (src/graph/traversal.ts, 4fdda779).

/// Which direct neighbours to list with all their call sites (fork #2909).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallSiteDirection {
    /// The symbols that call the requested symbol.
    Callers,
    /// The symbols the requested symbol calls.
    Callees,
}
