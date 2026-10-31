//! `first_binding`: the earliest node a default export can bind to.

use super::binding_kinds::BINDING_KINDS;
use crate::shared::Node;

/// The earliest (by line, then column) node among `named` whose kind is in `BINDING_KINDS`.
pub fn first_binding(named: Vec<Node>) -> Option<Node> {
    named
        .into_iter()
        .filter(|n| BINDING_KINDS.contains(&n.kind))
        .min_by_key(|n| (n.start_line, n.start_column))
}
