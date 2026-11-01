//! `typed_receiver_call`: a member call on a receiver whose declaration gives its type.

use super::is_method_owner_kind::is_method_owner_kind;
use super::is_undeclared_type_name::is_undeclared_type_name;
use crate::resolve::context::ResolutionContext;
use crate::resolve::name_match::method_on_type::resolve_method_on_type;
use crate::resolve::name_match::receiver_type::{
    infer_local_receiver_type, infer_member_receiver_type, is_member_typed_language,
    type_parameter_bound,
};
use crate::resolve::swift::type_visibility::SwiftMemo;
use crate::resolve::types::{ResolvedBy, ResolvedRef, UnresolvedRef};

/// A dotted call's receiver typed by its declaration, and the method looked up on that type (fork `matchMethodCall`'s
/// inference block, #1108): a local or parameter of the calling function, else (member-typed languages) a field or
/// property of the class around it; a type parameter stands for its bound. `Some(answer)` when the type decides:
/// the method found on it (0.9, instance-method), or no edge when the receiver's type is a built-in (a lowercase
/// member type), an unbounded type parameter, or a type the project does not declare (`let d = JSONDecoder()`).
/// `None` when nothing types the receiver, or a project type lacks the method, and the strategies after this decide.
pub(crate) fn typed_receiver_call(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<Option<ResolvedRef>> {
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
    let mut type_name = inferred?;
    if member_typed
        && !ctx
            .get_nodes_by_name(&type_name)
            .iter()
            .any(is_method_owner_kind)
    {
        match type_parameter_bound(&type_name, r, ctx) {
            Some(None) => return Some(None),
            Some(Some(bound)) => type_name = bound,
            None => {}
        }
    }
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
