//! `dart_extension_owner_of`: the extension a Dart member is declared in.

use std::sync::{Arc, PoisonError};

use super::super::chain_text::DartExtensionOwner;
use super::super::dart_head::DartHead;
use super::dart_extension_decl::dart_extension_decl;
use crate::name_match::receiver_type::class_type_parameters;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::ResolutionContext;
use ::shared::{Node, NodeKind};

/// The extension `member` is declared in (fork `dartExtensionOwner`, `name-matcher.ts:6241-6260`): the class node of
/// its file whose qualified name owns it and whose lines hold its first, read as an extension
/// (`dart_extension_decl`). Its `on` types are the head's supertypes (`DartHead::of`), and it is universal when it is
/// `on` exactly one type and that is a type parameter it declares (`extension ObjectX<T> on T`). `None` for a
/// class's, mixin's or enum's member, or a member owned by nothing. Kept in `memo` per member id until
/// `DartMemo::clear`; worked out with the chain memo's lock released.
pub(crate) fn dart_extension_owner_of(
    member: &Node,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Option<Arc<DartExtensionOwner>> {
    if let Some(known) = memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner).extension_owners.get(&member.id) {
        return known.clone();
    }
    let found = owner_of(member, ctx, memo).map(Arc::new);
    memo.dart.chain.lock().unwrap_or_else(PoisonError::into_inner).extension_owners.insert(member.id.clone(), found.clone());
    found
}

/// The extension owning `member`, read afresh.
fn owner_of(member: &Node, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> Option<DartExtensionOwner> {
    let (owner_qn, _) = member.qualified_name.rsplit_once("::").filter(|(qn, _)| !qn.is_empty())?;
    let owner = ctx.get_nodes_in_file(&member.file_path).into_iter().find(|n| {
        n.qualified_name == owner_qn
            && n.kind == NodeKind::Class
            && n.start_line <= member.start_line
            && n.end_line >= member.start_line
    })?;
    let named = dart_extension_decl(&owner, ctx, memo)?;
    let on = DartHead::of(&owner, ctx).supers;
    let universal = on.len() == 1 && class_type_parameters(&owner, ctx).contains(&on[0]);
    Some(DartExtensionOwner { on, named, universal })
}
