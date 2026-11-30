//! `HttpRoute`: a route node read as method and segments (fork 4fdda779, tier-synthesizer.ts:377-381).

use ::shared::Node;

/// A route node read as `METHOD /path`.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct HttpRoute {
    /// The route node.
    pub(super) node: Node,
    /// The upper-cased method, one of the HTTP verbs.
    pub(super) method: String,
    /// The path's non-empty `/`-separated segments, as written (`{id}`, `:id`).
    pub(super) segs: Vec<String>,
}
