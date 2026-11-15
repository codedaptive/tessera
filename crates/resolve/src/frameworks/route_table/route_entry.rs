//! A parameterized route (fork frameworks/expo-router.ts:599-602).

use ::shared::Node;

/// A route whose path takes parameters, with that path split into segments after the leading `/`.
#[derive(Debug, Clone)]
pub(crate) struct RouteEntry {
    pub(crate) node: Node,
    pub(crate) segs: Vec<String>,
}
