//! `resolve_method_on_type`: a method of a known type, or of a type it extends or conforms to.

use super::rust_inherent_methods::rust_inherent_methods;
use super::supertype_names::supertype_names;
use ::resolve_base::context::ResolutionContext;
use crate::name_match::prefer_call_site_file;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::types::same_language_family;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// How deep the walk through supertypes goes (the fork's `depth < 4`).
const MAX_SUPERTYPE_DEPTH: u32 = 4;

/// The method `method_name` of the type `type_name` (fork `resolveMethodOnType`): a method of the reference's language
/// family whose qualified name is `type_name::method_name` or ends `::type_name::method_name` (in-class or out-of-line).
/// With none, the method a supertype supplies, walked by name (`supertype_names`) four levels deep, so a Swift
/// protocol-extension member reaches a conforming type; the walk only finds a method that exists, so a wrong type
/// gives no edge. Rust narrows a mixed inherent/trait pool when at most one declared type has the name. Then among
/// several, the call site's own file first, then index order; a function value needs exactly one.
///
/// The fork's other ordering branches for Go packages, Kotlin extensions, Dart
/// extensions, Java/Kotlin import FQNs, C++ translation units and Ruby method kinds come with those languages, and its
/// `preferredFqn` argument with them (it says nothing for Swift); a TS/JS imported class's file is preferred by
/// `resolve_method_on_pinned_type`.
pub(crate) fn resolve_method_on_type(
    type_name: &str,
    method_name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    confidence: f64,
    by: ResolvedBy,
) -> Option<ResolvedRef> {
    on_type(type_name, method_name, r, ctx, swift, confidence, by, 0)
}

/// The methods named `method_name` of `r`'s language family whose qualified name is `type_name::method_name` or ends
/// `::type_name::method_name`.
pub(crate) fn methods_of(
    type_name: &str,
    method_name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Vec<Node> {
    let want = format!("{type_name}::{method_name}");
    let tail = format!("::{want}");
    ctx.get_nodes_by_name(method_name)
        .into_iter()
        .filter(|m| m.kind == NodeKind::Method && same_language_family(m.language, r.language))
        .filter(|m| m.qualified_name == want || m.qualified_name.ends_with(&tail))
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn on_type(
    type_name: &str,
    method_name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    confidence: f64,
    by: ResolvedBy,
    depth: u32,
) -> Option<ResolvedRef> {
    let matches = methods_of(type_name, method_name, r, ctx);
    if matches.is_empty() {
        if depth >= MAX_SUPERTYPE_DEPTH {
            return None;
        }
        return supertype_names(type_name, r.language, ctx, swift)
            .iter()
            .find_map(|s| on_type(s, method_name, r, ctx, swift, confidence, by, depth + 1));
    }
    let matches = rust_inherent_methods(matches, type_name, r.language, ctx);
    if r.reference_kind == ReferenceKind::FunctionRef && matches.len() != 1 {
        return None;
    }
    let chosen = prefer_call_site_file(matches, &r.file_path)
        .into_iter()
        .next()?;
    Some(ResolvedRef::new(r, &chosen.id, confidence, by))
}
