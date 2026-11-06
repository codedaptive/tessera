//! `rust_shared_receiver_call`: shared Rust inference retains the exclusive reader's unread binding line.

use super::is_undeclared_type_name::is_undeclared_type_name;
use crate::resolve::context::ResolutionContext;
use crate::resolve::name_match::{
    method_on_type::resolve_method_on_type, prefer_call_site_file,
    receiver_type::infer_local_receiver_evidence,
};
use crate::resolve::rust::{
    calls::rust_through_wrapper, modules::is_rust_module_item_kind,
    scope::is_rust_trait_impl_method, RustCx, RustMemo,
};
use crate::resolve::swift::type_visibility::SwiftMemo;
use crate::resolve::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use crate::shared::{Language, NodeKind};

fn project_pin(ctx: &dyn ResolutionContext) -> bool {
    ctx.get_nodes_by_name("Pin").iter().any(|n| {
        n.language == Language::Rust
            && is_rust_module_item_kind(n.kind)
            && !matches!(
                n.kind,
                NodeKind::Function | NodeKind::Variable | NodeKind::Constant
            )
    })
}

/// The exclusive reader decides readable pinned bindings first. For unread pointees, look up Pin wrapper impls
/// without guessing a held type or rereading the binding; std-owned methods have no project target.
fn unread_pin(method: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let memo = RustMemo::default();
    let cx = RustCx { ctx, memo: &memo };
    let methods = rust_through_wrapper("Pin", method, Vec::new(), None, cx);
    let inherent: Vec<_> = methods
        .iter()
        .filter(|m| !is_rust_trait_impl_method(m, cx))
        .cloned()
        .collect();
    let picked = if inherent.is_empty() {
        methods
    } else {
        inherent
    };
    let chosen = prefer_call_site_file(picked, &r.file_path)
        .into_iter()
        .next()?;
    Some(ResolvedRef::new(
        r,
        &chosen.id,
        0.9,
        ResolvedBy::InstanceMethod,
    ))
}

/// `None` leaves the shared name strategies open; `Some(None)` rejects an outside inferred type, including one
/// hidden by the unread binding. A project type read on the wrong line is discarded instead of lending its method.
pub(crate) fn rust_shared_receiver_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    binding_line: Option<usize>,
) -> Option<Option<ResolvedRef>> {
    let (type_name, line) = infer_local_receiver_evidence(receiver, r, ctx)?;
    if binding_line.is_some_and(|binding| binding != line) {
        return is_undeclared_type_name(&type_name, r, ctx).then_some(None);
    }
    if type_name == "Pin" && !project_pin(ctx) {
        return Some(unread_pin(method, r, ctx));
    }
    resolve_method_on_type(
        &type_name,
        method,
        r,
        ctx,
        swift,
        0.9,
        ResolvedBy::InstanceMethod,
    )
    .map(Some)
    .or_else(|| is_undeclared_type_name(&type_name, r, ctx).then_some(None))
}
