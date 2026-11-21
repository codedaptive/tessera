//! `scope_has_bases`: whether a C++ scope is a class that derives from others.

use ::resolve_base::context::ResolutionContext;
use ::shared::{Language, NodeKind};

/// Whether `scope` names a C or C++ class, struct or union with a base, resolved or not. The fork's lookup looks a
/// name up in each class scope and then in its bases (`memberOf` from `lookupUnqualified`, cpp-type-aliases.ts:578-614);
/// the base step is not ported, so a name such a scope misses may still be a base's member.
pub(super) fn scope_has_bases(scope: &str, ctx: &dyn ResolutionContext) -> bool {
    ctx.get_nodes_by_qualified_name(scope).iter().any(|c| {
        matches!(c.language, Language::C | Language::Cpp)
            && matches!(c.kind, NodeKind::Class | NodeKind::Struct | NodeKind::Union)
            && (!ctx.get_supertype_nodes(&c.id).is_empty()
                || !ctx.get_unresolved_supertype_names(&c.id).is_empty())
    })
}
