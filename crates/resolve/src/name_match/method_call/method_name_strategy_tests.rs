//! A member call guessed by its method's name.

use super::method_name_strategy::method_name_strategy;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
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
    let m = method_name_strategy(receiver, method_name, &r, ctx, &JsImportResolver::new())?;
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
fn zut_the_one_method_of_the_name() {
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
fn zut_a_std_name_on_a_receiver_that_does_not_name_the_owner_is_no_guess() {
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
fn zut_the_caller_through_another_object_is_no_guess() {
    let ctx = context_of(vec![method("unbind", "W::unbind", "Sources/W.swift")]);
    assert_eq!(guess(&ctx, "wrapped", "unbind", "unbind"), None);
}

#[test]
fn zut_several_are_scored_by_the_receivers_words() {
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

fn guess_in(ctx: &MemoryContext, file: &str, language: Language, receiver: &str, name: &str) -> Option<(String, f64)> {
    let r = uref("c", &format!("{receiver}.{name}"), EdgeKind::Calls.into(), file, language, 2);
    let m = method_name_strategy(receiver, name, &r, ctx, &JsImportResolver::new())?;
    Some((ctx.get_node_by_id(&m.target_node_id)?.qualified_name, m.confidence))
}

fn owned(id: &str, qn: &str, file: &str, language: Language) -> Node {
    let name = qn.rsplit("::").next().unwrap();
    node(id, NodeKind::Method, name, qn, file, language, 1)
}

#[test]
fn zut_a_python_chain_takes_no_lone_guess_but_its_last_link_may_name_the_owner() {
    // name-matcher.ts:25407,25415,25457: one method through a chain goes to the scoring, never the lone guess.
    let mut ctx = MemoryContext::default();
    ctx.add_file("app.py", "self.a.b.go()\n");
    ctx.add_node(owned("leaf", "Leaf::go", "leaf.py", Language::Python));
    assert_eq!(guess_in(&ctx, "app.py", Language::Python, "self.a.b", "go"), None);
    assert_eq!(guess_in(&ctx, "app.py", Language::Python, "b", "go"), Some(("Leaf::go".into(), 0.7)));
    assert_eq!(
        guess_in(&ctx, "app.py", Language::Python, "self.leaf", "go"),
        Some(("Leaf::go".into(), 0.65))
    );
}

#[test]
fn zut_a_python_std_name_needs_a_receiver_naming_its_owner() {
    // name-matcher.ts:25429-25431 with PYTHON_STD_METHODS (:6732-6739).
    let mut ctx = MemoryContext::default();
    ctx.add_file("app.py", "options.setdefault(k, v)\n");
    ctx.add_node(owned("reg", "Registry::setdefault", "opts.py", Language::Python));
    assert_eq!(guess_in(&ctx, "app.py", Language::Python, "options", "setdefault"), None);
    assert_eq!(
        guess_in(&ctx, "app.py", Language::Python, "registry", "setdefault"),
        Some(("Registry::setdefault".into(), 0.7))
    );
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_js_file_assigning_the_member_itself_takes_no_lone_guess_from_elsewhere() {
        // name-matcher.ts:25416: the bundle's own `Sha256.prototype.update` beats the one `update` in another file.
        let mut ctx = MemoryContext::default();
        ctx.add_file("bundle.js", "Sha256.prototype.update = function (d) {};\nbuffer.update(d);\n");
        ctx.add_node(owned("h", "History::update", "history.js", Language::Javascript));
        assert_eq!(guess_in(&ctx, "bundle.js", Language::Javascript, "buffer", "update"), None);
        ctx.add_file("plain.js", "buffer.update(d);\n");
        assert_eq!(
            guess_in(&ctx, "plain.js", Language::Javascript, "buffer", "update"),
            Some(("History::update".into(), 0.7))
        );
    }
}
