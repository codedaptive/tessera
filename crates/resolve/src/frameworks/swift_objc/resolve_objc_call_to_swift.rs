//! Resolve an Objective-C selector to the first explicitly exposed Swift method or function.
//! The fork's 0.6 confidence reflects a bridge-name guess rather than an exact in-language match.

use super::{
    declaration_source_window::declaration_source_window, is_objc_exposed::is_objc_exposed,
    swift_base_names_for_objc_selector::swift_base_names_for_objc_selector,
};
use crate::resolve::{
    context::ResolutionContext,
    types::{ResolvedBy, ResolvedRef, UnresolvedRef},
};
use crate::shared::{Language, NodeKind};

pub(super) fn resolve_objc_call_to_swift(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let selector = r.reference_name.rsplit('.').next()?;
    if !selector.contains(':') {
        return None;
    }
    for candidate in swift_base_names_for_objc_selector(selector) {
        if let Some(target) = ctx.get_nodes_by_name(&candidate).into_iter().find(|node| {
            node.language == Language::Swift
                && matches!(node.kind, NodeKind::Method | NodeKind::Function)
                && is_objc_exposed(&declaration_source_window(node, ctx))
        }) {
            return Some(ResolvedRef::new(r, &target.id, 0.6, ResolvedBy::Framework));
        }
    }
    None
}
