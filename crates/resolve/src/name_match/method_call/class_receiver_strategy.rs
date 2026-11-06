//! `class_receiver_strategy`: a call through a class named like its receiver.

use super::class_strategy_method::class_strategy_method;
use super::inherited_class_method::inherited_class_method;
use super::is_method_owner_kind::is_method_owner_kind;
use super::reachable_classes::reachable_classes;
use crate::resolve::context::ResolutionContext;
use crate::resolve::name_match::prefer_call_site_file;
use crate::resolve::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use crate::shared::Node;

/// Strategy 1 of the fork's `matchMethodCall`: a receiver that names a class (`Logger.log()`, `Logger::log()`) calls
/// that class's method or one it inherits (`class_strategy_method`) on the first class the call may mean
/// (`reachable_classes`): 0.85, qualified-name. Else a method a supertype of any same-language class of that name
/// declares (0.8). The fork's C++ (`cppMethodOf`), C# namespace, VB.NET project and Kotlin extension rules come with
/// those languages.
pub(crate) fn class_receiver_strategy(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    for class in reachable_classes(receiver, r, ctx) {
        if let Some(found) = class_strategy_method(&class, method, ctx) {
            return Some(ResolvedRef::new(
                r,
                &found.id,
                0.85,
                ResolvedBy::QualifiedName,
            ));
        }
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
