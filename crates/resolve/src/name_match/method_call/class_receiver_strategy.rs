//! `class_receiver_strategy`: a call through a class named like its receiver.

use super::class_strategy_method::class_strategy_method;
use super::inherited_class_method::inherited_class_method;
use super::is_method_owner_kind::is_method_owner_kind;
use super::reachable_classes::reachable_classes;
use crate::name_match::php::php_facade_method;
use crate::name_match::php::php_file_names_class;
use ::resolve_base::context::ResolutionContext;
use crate::name_match::prefer_call_site_file;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;

/// Strategy 1 of the fork's `matchMethodCall` (name-matcher.ts:25106-25175): a receiver that names a class
/// (`Logger.log()`, `Logger::log()`) calls that class's method or one it inherits (`class_strategy_method`) on the
/// first class the call may mean (`reachable_classes`): 0.85, qualified-name. Else a method a supertype of any
/// same-language class of that name declares (0.8).
///
/// PHP (:25124-25127, :25165-25166, :25170): the classes the calling file can name (`php_file_names_class`) come
/// first, the rest after, each in its order; a class with no such method may be a Laravel facade, whose target's
/// method it takes (`php_facade_method`, 0.85); and nothing is taken from the classes' supertypes after the loop.
/// The fork reorders before its per-class filters, which `reachable_classes` applies here; a filter keeps the order,
/// so the result is the same. The fork's C++ (`cppMethodOf`), C# namespace, VB.NET project and Kotlin extension rules
/// come with those languages.
pub(crate) fn class_receiver_strategy(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let php = r.language == Language::Php;
    let mut classes = reachable_classes(receiver, r, ctx);
    if php {
        let (named, rest): (Vec<Node>, Vec<Node>) =
            classes.into_iter().partition(|c| php_file_names_class(c, &r.file_path, ctx));
        classes = named.into_iter().chain(rest).collect();
    }
    for class in classes {
        let found = class_strategy_method(&class, method, ctx)
            .or_else(|| if php { php_facade_method(&class, method, ctx) } else { None });
        if let Some(found) = found {
            return Some(ResolvedRef::new(
                r,
                &found.id,
                0.85,
                ResolvedBy::QualifiedName,
            ));
        }
    }
    if php {
        return None;
    }
    let owners: Vec<Node> = ctx
        .get_nodes_by_name(receiver)
        .into_iter()
        .filter(|c| is_method_owner_kind(c) && c.language == r.language)
        .collect();
    let same_language = prefer_call_site_file(owners, &r.file_path);
    let inherited = inherited_class_method(&same_language, method, ctx)?;
    Some(ResolvedRef::new(
        r,
        &inherited.id,
        0.8,
        ResolvedBy::QualifiedName,
    ))
}
