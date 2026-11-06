//! `Scored`: a declaration with how deep its scope is.

use crate::shared::Node;

/// A candidate declaration of a type name, and the scope depth at which the site may name it.
#[derive(Debug, Clone)]
pub(super) struct Scored {
    pub(super) node: Node,
    pub(super) depth: usize,
}
