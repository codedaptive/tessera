//! `ts_method_up_chain`: a TS/JS class's or interface's method, its own or the nearest supertype's.

use super::is_ts_class_member::is_ts_class_member;
use super::ts_base_walk_depth::TS_BASE_WALK_DEPTH;
use super::ts_head_supertypes::ts_head_supertypes;
use super::ts_named_type::ts_named_type;
use super::ts_own_method::ts_own_method;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Node, NodeKind};

/// The method `name` of `cls`, `depth` classes up from the field's type (fork `tsMethodUpChain`,
/// `name-matcher.ts:30600-30626`): its own (`ts_own_method`); else None when `cls` declares a property or field of
/// that name (a function-typed field is what the call calls, but no method to link) or sits at `TS_BASE_WALK_DEPTH`;
/// else the first found up each supertype its head writes (`ts_head_supertypes`, `extends` before `implements`; None
/// for a head whose `extends` part is not a name), each the class or interface `cls`'s file names by it
/// (`ts_named_type`), a
/// supertype not found or `cls` itself skipped. The fork also answers whether every supertype was found, which only
/// steers its fallbacks after this lookup (:31031-31068, `resolveMethodOnType`); this port has none, so the method
/// or None is the whole answer.
pub(super) fn ts_method_up_chain(
    cls: &Node,
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
    depth: usize,
) -> Option<Node> {
    if let Some(own) = ts_own_method(cls, name, ctx) {
        return Some(own);
    }
    let property = ctx.get_nodes_in_file(&cls.file_path).iter().any(|n| {
        n.name == name && matches!(n.kind, NodeKind::Property | NodeKind::Field) && is_ts_class_member(n, cls)
    });
    if property || depth >= TS_BASE_WALK_DEPTH {
        return None;
    }
    ts_head_supertypes(cls, ctx)?.iter().find_map(|written| {
        let base = ts_named_type(written, cls, r, ctx, imports).filter(|base| base.id != cls.id)?;
        ts_method_up_chain(&base, name, r, ctx, imports, depth + 1)
    })
}
