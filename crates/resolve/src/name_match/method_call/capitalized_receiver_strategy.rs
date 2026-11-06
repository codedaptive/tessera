//! `capitalized_receiver_strategy`: a call on an instance named after its class.

use super::class_strategy_method::class_strategy_method;
use super::reachable_classes::reachable_classes;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;

/// Strategy 2 of the fork's `matchMethodCall`: a receiver whose capitalized form names a class (`permissionEngine` for
/// `PermissionEngine`, `store` for `Store`) calls that class's method or one it inherits, on the first class the call
/// may mean (`reachable_classes`): 0.8, instance-method, a guess by name. `None` when capitalizing changes nothing (the
/// receiver already was a class name, which strategy 1 tried).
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
    reachable_classes(&capitalized, r, ctx)
        .iter()
        .find_map(|class| {
            let found = class_strategy_method(class, method, ctx)?;
            let mut m = ResolvedRef::new(r, &found.id, 0.8, ResolvedBy::InstanceMethod);
            m.by_name = true;
            Some(m)
        })
}
