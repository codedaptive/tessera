//! The same-named method whose owner the receiver is named after.

use super::receiver_word_guess::receiver_word_guess;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn method(id: &str, qn: &str, file: &str) -> Node {
    node(id, NodeKind::Method, "run", qn, file, Language::Swift, 1)
}

fn pick(targets: Vec<Node>, receiver: &str, std_name: bool, caller_text: &str) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Sources/U.swift", caller_text);
    let r = uref(
        "caller",
        "x.run",
        EdgeKind::Calls.into(),
        "Sources/U.swift",
        Language::Swift,
        1,
    );
    receiver_word_guess(targets, receiver, std_name, &r, &ctx).map(|n| n.id)
}

#[test]
fn the_owner_sharing_most_of_the_receivers_words() {
    let targets = vec![
        method("rule", "PermissionRuleEngine::run", "a.swift"),
        method("job", "JobRunner::run", "b.swift"),
    ];
    assert_eq!(
        pick(targets.clone(), "permissionEngine", false, "").as_deref(),
        Some("rule")
    );
    assert_eq!(pick(targets, "worker", false, ""), None);
}

#[test]
fn a_whole_name_beats_a_shared_last_word() {
    let targets = vec![
        method("redis", "RedisCacheClient::run", "a.swift"),
        method("client", "Client::run", "b.swift"),
    ];
    assert_eq!(
        pick(targets, "client", false, "").as_deref(),
        Some("client")
    );
}

#[test]
fn a_std_name_needs_the_owner_named_and_a_double_needs_naming() {
    let targets = vec![
        method("heap", "TopKHeap::run", "a.swift"),
        method("bag", "Bag::run", "b.swift"),
    ];
    assert_eq!(pick(targets.clone(), "items", true, ""), None);
    let doubles = vec![
        method("mock", "MockedRunner::run", "a.swift"),
        method("x", "Other::run", "b.swift"),
    ];
    assert_eq!(pick(doubles.clone(), "runner", false, ""), None);
    assert_eq!(
        pick(doubles, "runner", false, "MockedRunner()").as_deref(),
        Some("mock")
    );
}

#[test]
fn never_the_caller_itself() {
    let targets = vec![
        method("caller", "JobRunner::run", "a.swift"),
        method("y", "Other::run", "b.swift"),
    ];
    assert_eq!(pick(targets, "jobRunner", false, ""), None);
}
