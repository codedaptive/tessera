//! The node kinds a component can be (4fdda779 frameworks/react.ts:519, 2391).

use ::shared::NodeKind;

/// COMPONENT_KINDS: what renders on its own.
pub(super) fn is_component_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Component | NodeKind::Function | NodeKind::Class
    )
}

/// EXPORTED_COMPONENT_KINDS: what a module can export as a component, a declaration or a value holding one.
pub(super) fn is_exported_component_kind(kind: NodeKind) -> bool {
    is_component_kind(kind) || matches!(kind, NodeKind::Constant | NodeKind::Variable)
}
