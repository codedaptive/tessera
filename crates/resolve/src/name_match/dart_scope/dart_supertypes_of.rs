//! `dart_supertypes_of`: the simple names a Dart type's declarations name as supertypes.

use super::dart_head::DartHead;
use super::dart_type_kinds::DART_TYPE_KINDS;
use ::resolve_base::context::ResolutionContext;
use ::shared::Language;

/// The simple names every Dart declaration of `type_name` extends, mixes in, implements, or (an extension or mixin)
/// sits `on`, in order (fork `dartSupertypesOf`, `name-matcher.ts:6157-6172`).
pub(crate) fn dart_supertypes_of(type_name: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    ctx.get_nodes_by_name(type_name)
        .iter()
        .filter(|decl| decl.language == Language::Dart && DART_TYPE_KINDS.contains(&decl.kind))
        .flat_map(|decl| DartHead::of(decl, ctx).supers)
        .collect()
}
