//! `match_ts_this_field_call`: resolve a TS/JS call on a field of the caller's own class.

use super::ts_field_declaration::ts_field_declaration;
use super::ts_own_method::ts_own_method;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{same_language_family, ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::NodeKind;

/// The confidence and strategy of a this-field call (fork `tsFieldCall`, `name-matcher.ts:31041`).
const CONFIDENCE: f64 = 0.85;

/// The class that owns the caller, by the last `::` segment before the caller's own name, among the classes and
/// components of that name in the reference's file and language family, in index order, the first whose body
/// declares `field` (fork `matchTsThisFieldCall`, `name-matcher.ts:30821-30853`, the calling class's own
/// declaration): that declared type's name.
fn field_type(field: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<String> {
    let caller = ctx.get_node_by_id(&r.from_node_id)?;
    let cut = caller.qualified_name.rfind("::").filter(|&cut| cut > 0)?;
    let owner = caller.qualified_name[..cut].rsplit("::").next().filter(|o| !o.is_empty())?;
    ctx.get_nodes_by_name(owner)
        .into_iter()
        .filter(|n| matches!(n.kind, NodeKind::Class | NodeKind::Component))
        .filter(|n| same_language_family(n.language, r.language) && n.file_path == r.file_path)
        .find_map(|cls| ts_field_declaration(&cls, field, ctx))
}

/// The method `method` on the type of `this.<field>`, the caller's class's field, for a TS/JS call written
/// `this.<field>.<method>()` (fork `matchTsThisFieldCall`, `name-matcher.ts:30821-30881`), at 0.85 as an instance
/// method. The type is the one the field's declaration names (`ts_field_declaration`): it must be a plain name
/// starting with an uppercase letter (fork `tsFieldCall` :31014-31015) and a class or interface the call's file
/// declares (`tsKnownTypeCall` :30699-30718 through `tsTypeDeclaredIn` :30513), and the method must be that type's
/// own (`ts_own_method`). Every other path is None, never a fallback: an empty or dotted field, a private `#f` or
/// element `f[]` field (the shapes fork `name-matcher.ts:24448-24459` sends here, which this port does not read),
/// a caller outside a class, an owner declared only in another file, a field this port cannot read, a qualified or
/// lowercase type, a type declared elsewhere, or a method only a supertype declares.
pub(crate) fn match_ts_this_field_call(
    field: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    // Fork :30828 declines an empty or dotted field. `ts_field_on_line` matches neither, nor `next[]`, so of these
    // declines only `#` changes an answer; the rest keep the fork's early exit.
    if field.is_empty() || field.contains(['.', '#', '[']) {
        return None;
    }
    let type_name = field_type(field, r, ctx)?;
    if type_name.contains('.') || !type_name.starts_with(|c: char| c.is_ascii_uppercase()) {
        return None;
    }
    let declared = ctx
        .get_nodes_in_file(&r.file_path)
        .into_iter()
        .find(|n| n.name == type_name && matches!(n.kind, NodeKind::Class | NodeKind::Interface))?;
    let found = ts_own_method(&declared, method, ctx)?;
    Some(ResolvedRef::new(r, &found.id, CONFIDENCE, ResolvedBy::InstanceMethod))
}
