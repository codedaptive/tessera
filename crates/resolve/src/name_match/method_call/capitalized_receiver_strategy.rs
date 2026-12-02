//! `capitalized_receiver_strategy`: a call on an instance named after its class.

use super::class_strategy_method::class_strategy_method;
use super::is_method_owner_kind::is_method_owner_kind;
use super::reachable_classes::reachable_classes;
use crate::name_match::php::php_file_names_class;
use crate::name_match::php::php_unnamed_class_method;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;

/// Strategy 2 of the fork's `matchMethodCall` (name-matcher.ts:25242-25294): a receiver whose capitalized form names a
/// class (`permissionEngine` for `PermissionEngine`, `store` for `Store`) calls that class's method or one it inherits,
/// on the first class the call may mean (`reachable_classes`): 0.8, instance-method, a guess by name. `None` when
/// capitalizing changes nothing (the receiver already was a class name, which strategy 1 tried). PHP's order and
/// method lookup are `php_class_method`'s.
pub(crate) fn capitalized_receiver_strategy(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let mut chars = receiver.chars();
    let capitalized: String = chars.next()?.to_uppercase().chain(chars).collect();
    if capitalized == receiver {
        return None;
    }
    let classes = reachable_classes(&capitalized, r, ctx);
    let found = if r.language == Language::Php {
        php_class_method(classes, &capitalized, method, r, ctx)
    } else {
        classes.iter().find_map(|class| class_strategy_method(class, method, ctx))
    }?;
    let mut m = ResolvedRef::new(r, &found.id, 0.8, ResolvedBy::InstanceMethod);
    m.by_name = true;
    Some(m)
}

/// The PHP branch (:25252-25253, :25274-25275): the classes the calling file can name (`php_file_names_class`) first,
/// each through `class_strategy_method`; then the rest, each through `php_unnamed_class_method`, which takes an
/// inherited method only when the class is the one PHP class of its name among every method owner so named, counted
/// before the reachability and test-path filters, as the fork counts them.
fn php_class_method(
    classes: Vec<Node>,
    class_name: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    let only_of_name = ctx
        .get_nodes_by_name(class_name)
        .iter()
        .filter(|c| is_method_owner_kind(c) && c.language == Language::Php)
        .count()
        == 1;
    let (named, rest): (Vec<Node>, Vec<Node>) =
        classes.into_iter().partition(|c| php_file_names_class(c, &r.file_path, ctx));
    named
        .iter()
        .find_map(|class| class_strategy_method(class, method, ctx))
        .or_else(|| {
            rest.iter()
                .find_map(|class| php_unnamed_class_method(class, method, only_of_name, ctx))
        })
}
