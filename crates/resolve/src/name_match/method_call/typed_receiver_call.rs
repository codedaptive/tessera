//! `typed_receiver_call`: a member call on a receiver whose declaration gives its type.

use super::is_method_owner_kind::is_method_owner_kind;
use super::is_undeclared_type_name::is_undeclared_type_name;
use super::rust_shared_receiver_call::rust_shared_receiver_call;
use ::resolve_base::context::ResolutionContext;
use crate::name_match::method_on_type::resolve_method_on_type;
use crate::name_match::receiver_type::infer_local_receiver_type;
use crate::name_match::receiver_type::infer_member_receiver_type;
use crate::name_match::receiver_type::is_member_typed_language;
use crate::name_match::receiver_type::type_parameter_bound;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

/// A local type, else a member type and its generic bound. Outer `None` means no evidence; `Some(None)` is a built-in
/// member or an unbounded type parameter, which cannot name a project method.
fn inferred_receiver(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Option<String>> {
    let member_typed = is_member_typed_language(r.language);
    let mut inferred = infer_local_receiver_type(receiver, r, ctx);
    if inferred.is_none() && member_typed {
        inferred = infer_member_receiver_type(receiver, r, ctx);
        if inferred
            .as_deref()
            .is_some_and(|t| t.starts_with(|c: char| c.is_ascii_lowercase()))
        {
            return Some(None);
        }
    }
    let type_name = inferred?;
    if member_typed
        && !ctx
            .get_nodes_by_name(&type_name)
            .iter()
            .any(is_method_owner_kind)
    {
        if let Some(bound) = type_parameter_bound(&type_name, r, ctx) {
            return Some(bound);
        }
    }
    Some(Some(type_name))
}

/// A dotted call's receiver typed by its declaration, and the method looked up on that type (fork `matchMethodCall`'s
/// inference block): a local or parameter, else (member-typed languages) a field/property or its type-parameter bound.
/// Rust pairs the shared declaration with the binding line the exclusive reader could not type. `Some(answer)`
/// decides the call, including an outside type's no-target; `None` leaves the remaining shared strategies open.
pub(crate) fn typed_receiver_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    rust_binding_line: Option<usize>,
) -> Option<Option<ResolvedRef>> {
    if r.language == Language::Rust {
        return rust_shared_receiver_call(receiver, method, r, ctx, swift, rust_binding_line);
    }
    let Some(type_name) = inferred_receiver(receiver, r, ctx)? else {
        return Some(None);
    };
    if let Some(found) = resolve_method_on_type(
        &type_name,
        method,
        r,
        ctx,
        swift,
        0.9,
        ResolvedBy::InstanceMethod,
    ) {
        return Some(Some(found));
    }
    let simple = type_name.rsplit('.').next().unwrap_or(&type_name);
    is_undeclared_type_name(simple, r, ctx).then_some(None)
}
