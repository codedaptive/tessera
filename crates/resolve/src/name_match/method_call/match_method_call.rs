//! `match_method_call`: a member call resolved through its receiver.

use super::capitalized_receiver_strategy::capitalized_receiver_strategy;
use super::class_receiver_strategy::class_receiver_strategy;
use super::keeps_type_receiver_open::keeps_type_receiver_open;
use super::method_name_strategy::method_name_strategy;
use super::names_external_type::names_external_type;
use super::split_method_ref::split_method_ref;
use super::typed_receiver_call::typed_receiver_call;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::types::same_language_family;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;

/// A `receiver.method` or `Class::method` call (fork `matchMethodCall`), in the fork's order: a dotted receiver typed
/// by its declaration (`typed_receiver_call`) decides when it can; then a receiver naming a class
/// (`class_receiver_strategy`); a receiver written as an outside type (`JSONDecoder.decode`, `Uuid::new_v4`) stops
/// here with no edge unless a same-family node of that name passes `keeps_type_receiver_open` (for Rust, C# and Java
/// only the fork's type kinds do, so an enum member or function named `Uuid` does not; for other languages any node
/// does; fork :25211-25220);
/// a Rust `module::function` path with a lowercase first segment (`fs::remove_file`, `task::spawn`) stops here too,
/// since it names a function in a module, never a type's method (fork :25221-25225); then a receiver named after a
/// class (`capitalized_receiver_strategy`); then a guess by the method's name (`method_name_strategy`).
///
/// Rust-exclusive self, typed-receiver and path decisions run before this strategy; an unread binding's line is
/// retained for the shared inference. The caller enables this for Swift and Rust only, so the C# and Java arm of the
/// type-kind rule applies once they are routed here; other languages' exclusive guards come with their features. The
/// JS family and Python reach `typed_receiver_call` directly, without the guesses that follow it here.
pub(crate) fn match_method_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
    rust_binding_line: Option<usize>,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    let (receiver, method, dotted) = split_method_ref(&r.reference_name)?;
    if dotted {
        if let Some(decided) =
            typed_receiver_call(receiver, method, r, ctx, swift, rust_binding_line, imports)
        {
            return decided;
        }
    }
    if let Some(found) = class_receiver_strategy(receiver, method, r, ctx) {
        return Some(found);
    }
    if names_external_type(receiver, r.language)
        && !ctx
            .get_nodes_by_name(receiver)
            .iter()
            .any(|n| {
                same_language_family(n.language, r.language)
                    && keeps_type_receiver_open(n.kind, r.language)
            })
    {
        return None;
    }
    if r.language == Language::Rust
        && !dotted
        && receiver.starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
    {
        return None;
    }
    capitalized_receiver_strategy(receiver, method, r, ctx)
        .or_else(|| method_name_strategy(receiver, method, r, ctx))
}
