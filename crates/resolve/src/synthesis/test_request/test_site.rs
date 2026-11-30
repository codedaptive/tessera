//! `TestSite`: a test's request with a readable path (fork 4fdda779, tier-synthesizer.ts:946-954).

use ::shared::Node;

/// A request a test makes, with the node it is made from (4fdda779 :946-954).
#[derive(Debug, Clone, PartialEq)]
pub(super) struct TestSite {
    /// The enclosing method or function, or the file node for a top-level call (a Pest closure).
    pub(super) from: Node,
    /// 1-based line of the call.
    pub(super) line: u32,
    /// The call's offset from its line start, in UTF-16 units as the fork counts.
    pub(super) column: u32,
    /// The call as written.
    pub(super) callee: String,
    /// The upper-cased method.
    pub(super) method: String,
    /// The path's segments, holes as `*`.
    pub(super) segs: Vec<String>,
    /// The path as the edge's `href` shows it.
    pub(super) display: String,
}
