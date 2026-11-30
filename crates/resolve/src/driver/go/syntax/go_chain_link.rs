//! `GoChainLink`: one link of a Go expression chain.

use super::GoChainLinkKind;

/// One link `go_chain_links` reads (fork `GoChainLink`, `src/resolution/name-matcher.ts:26642-26646`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GoChainLink {
    pub(crate) kind: GoChainLinkKind,
    /// An operand's or selector's name, an assertion's type, what a call's, an index's or a composite literal's
    /// brackets hold.
    pub(crate) text: String,
}
