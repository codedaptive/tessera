//! A route an href names, with the arm that named it (fork frameworks/nextjs.ts:174-179).

use crate::frameworks::href::HrefLiteral;
use ::shared::Node;

/// The route node, and the arm of the href expression it came from; the arm's `display` is the edge's `href`.
#[derive(Debug, Clone)]
pub(crate) struct HrefDestination {
    pub(crate) node: Node,
    pub(crate) href: HrefLiteral,
}
