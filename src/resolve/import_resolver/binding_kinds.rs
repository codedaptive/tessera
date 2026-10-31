//! `BINDING_KINDS`: the kinds a default export can bind to.

use crate::shared::NodeKind;

/// The kinds a default export can bind to.
pub const BINDING_KINDS: [NodeKind; 5] = [
    NodeKind::Function,
    NodeKind::Class,
    NodeKind::Component,
    NodeKind::Constant,
    NodeKind::Variable,
];
