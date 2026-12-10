//! `is_dart_type_ref`: does a Dart reference name a type by a plain name?

use ::resolve_base::source_text::is_plain_identifier;
use ::resolve_base::types::is_inheritance_ref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

/// The fork's `dartTypeRef` (`name-matcher.ts:14553`): a Dart `references` or inheritance reference by a plain name —
/// a declared type, a supertype, the `Color` of `Color.red` — which is in scope as a bare call is, or through its
/// import prefix.
pub(crate) fn is_dart_type_ref(r: &UnresolvedRef) -> bool {
    r.language == Language::Dart
        && (r.reference_kind == ReferenceKind::Edge(EdgeKind::References) || is_inheritance_ref(r))
        && is_plain_identifier(&r.reference_name)
}
