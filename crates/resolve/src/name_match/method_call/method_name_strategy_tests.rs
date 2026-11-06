//! A member call guessed by its method's name.

use super::method_name_strategy::method_name_strategy;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn method(id: &str, qn: &str, file: &str) -> Node {
    let name = qn.rsplit("::").next().unwrap();
    node(id, NodeKind::Method, name, qn, file, Language::Swift, 1)
}

fn guess(
    ctx: &MemoryContext,
    receiver: &str,
    method_name: &str,
    from: &str,
) -> Option<(String, f64)> {
    let r = uref(
        from,
        &format!("{receiver}.{method_name}"),
        EdgeKind::Calls.into(),
        "Sources/U.swift",
        Language::Swift,
        1,
    );
    let m = method_name_strategy(receiver, method_name, &r, ctx)?;
    assert_eq!(
        (m.resolved_by, m.by_name),
        (ResolvedBy::InstanceMethod, true)
    );
    Some((
        ctx.get_node_by_id(&m.target_node_id)?.qualified_name,
        m.confidence,
    ))
}

#[test]
fn the_one_method_of_the_name() {
    let ctx = context_of(vec![method(
        "a",
        "ImageCache::imageCachedType",
        "Sources/C.swift",
    )]);
    assert_eq!(
        guess(&ctx, "anything", "imageCachedType", "c"),
        Some(("ImageCache::imageCachedType".into(), 0.7))
    );
}

#[test]
fn a_std_name_on_a_receiver_that_does_not_name_the_owner_is_no_guess() {
    let ctx = context_of(vec![method("h", "TopKHeap::sorted", "Sources/D.swift")]);
    assert_eq!(guess(&ctx, "arr", "sorted", "c"), None);
    assert_eq!(
        guess(&ctx, "heap", "sorted", "c"),
        Some(("TopKHeap::sorted".into(), 0.7))
    );
    assert_eq!(
        guess(&ctx, "self", "sorted", "c"),
        Some(("TopKHeap::sorted".into(), 0.7))
    );
}

#[test]
fn the_caller_through_another_object_is_no_guess() {
    let ctx = context_of(vec![method("unbind", "W::unbind", "Sources/W.swift")]);
    assert_eq!(guess(&ctx, "wrapped", "unbind", "unbind"), None);
}

#[test]
fn several_are_scored_by_the_receivers_words() {
    let ctx = context_of(vec![
        method("rule", "PermissionRuleEngine::check", "Sources/P.swift"),
        method("job", "JobRunner::check", "Sources/J.swift"),
    ]);
    assert_eq!(
        guess(&ctx, "permissionEngine", "check", "c"),
        Some(("PermissionRuleEngine::check".into(), 0.65))
    );
    assert_eq!(guess(&ctx, "other", "check", "c"), None);
}
