//! `match_vb_type_member_read`: a VB.NET `Type.Member` read, resolved to the member and the type.

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

use super::{
    is_vb_value_bound, parse_vb_type_member_read, read_through, vb_own_member, vb_type_owners,
};

/// Resolves a VB.NET `references` read `Head.Member` where `Head` is a project type's name (fork `matchVbMemberRead`,
/// vbnet-receivers.ts:1728-1804, its through-type branch with no middle links): the member the type declares itself,
/// at 0.9, with the type as a second target unless the read is inside it (`read_through`). `None`, leaving the
/// reference to the other strategies, when the name is not such a read, `Head` is bound as a value there, `Head` is
/// not exactly one project type, the type declares no such member, or the member is a method (the fork's run and
/// `AddressOf` handling, :1791-1799, is not ported). The type is looked up before the binding check, which reads the
/// file; both must pass, so the order changes no answer.
pub(crate) fn match_vb_type_member_read(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    if r.language != Language::Vbnet
        || r.reference_kind != ReferenceKind::Edge(EdgeKind::References)
    {
        return None;
    }
    let (head, member) = parse_vb_type_member_read(&r.reference_name)?;
    let owners = vb_type_owners(&head, r, ctx)?;
    if is_vb_value_bound(&head, r, ctx) {
        return None;
    }
    let member = vb_own_member(&owners, &member, r, ctx)?;
    if member.kind == NodeKind::Method {
        return None;
    }
    read_through(&member, &owners, r, ctx, 0.9)
}
