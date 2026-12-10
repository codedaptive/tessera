//! `counts_as_call`: whether an edge the caller, callee and call-site walks follow makes its source a caller of
//! its target.

use ::shared::{Edge, EdgeKind, NodeKind};
use serde_json::Value;

/// The targets a `references` edge does not call: types and values. A reference to one is a type position
/// (`x: Row`, `impl Channel`) or a constant or variable read (`LIMIT`, `MessageKind::Ping`), not a call. Property
/// and Field are not here (an accessor or ObjC property getter is called through them), nor Component (a JSX use
/// renders it), nor Function and Method (a callback referenced by name).
const NOT_CALLED_KINDS: [NodeKind; 11] = [
    NodeKind::Class,
    NodeKind::Struct,
    NodeKind::Interface,
    NodeKind::Trait,
    NodeKind::Protocol,
    NodeKind::Enum,
    NodeKind::EnumMember,
    NodeKind::TypeAlias,
    NodeKind::Union,
    NodeKind::Constant,
    NodeKind::Variable,
];

/// False only for a `references` edge into a type or value target (`NOT_CALLED_KINDS`) that does not carry
/// `fnRef: true`, the mark resolve sets on a function or class passed by name as a callback.
pub(super) fn counts_as_call(edge: &Edge, target_kind: NodeKind) -> bool {
    let fn_ref = edge.metadata.as_ref().and_then(|m| m.get("fnRef")) == Some(&Value::Bool(true));
    edge.kind != EdgeKind::References || fn_ref || !NOT_CALLED_KINDS.contains(&target_kind)
}
