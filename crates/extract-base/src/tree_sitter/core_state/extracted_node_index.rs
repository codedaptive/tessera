//! Position of a created symbol in this extraction's `result.nodes`.

/// An index into `result.nodes`, never a graph ID or a syntax-node ID, so it never enters a `WalkedSyntaxIds`.
pub(crate) type ExtractedNodeIndex = usize;
