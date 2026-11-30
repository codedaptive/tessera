//! Qualified-name matching: exact hit, same-file preference, partial match at a scope boundary.

use super::match_by_qualified_name;
use crate::driver::go::GoMemo;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn call(name: &str, file: &str, language: Language) -> UnresolvedRef {
    uref("caller", name, EdgeKind::Calls.into(), file, language, 5)
}

fn method(id: &str, name: &str, qualified: &str, file: &str, language: Language) -> Node {
    node(id, NodeKind::Method, name, qualified, file, language, 1)
}

fn target(r: &UnresolvedRef, nodes: Vec<Node>) -> Option<(String, f64)> {
    match_by_qualified_name(r, &context_of(nodes), &GoMemo::default()).map(|m| {
        assert_eq!(m.resolved_by, ResolvedBy::QualifiedName);
        (m.target_node_id, m.confidence)
    })
}

#[test]
fn a_bare_name_is_not_qualified() {
    let nodes = vec![method(
        "m",
        "save",
        "u.ts::save",
        "u.ts",
        Language::Typescript,
    )];
    assert_eq!(
        target(&call("save", "a.ts", Language::Typescript), nodes),
        None
    );
}

#[test]
fn an_exact_qualified_name_gets_point_ninety_five() {
    let nodes = vec![method(
        "m",
        "save",
        "user.ts::User::save",
        "user.ts",
        Language::Typescript,
    )];
    let got = target(
        &call("user.ts::User::save", "main.ts", Language::Typescript),
        nodes,
    );
    assert_eq!(got, Some(("m".into(), 0.95)));
}

#[test]
fn among_several_exact_hits_the_call_sites_file_wins() {
    let nodes = vec![
        method("a", "log", "Logger::log", "a/svc.cc", Language::Cpp),
        method("b", "log", "Logger::log", "b/svc.cc", Language::Cpp),
    ];
    let got = target(&call("Logger::log", "b/svc.cc", Language::Cpp), nodes);
    assert_eq!(got, Some(("b".into(), 0.95)));
}

#[test]
fn a_partial_match_needs_a_scope_boundary() {
    let nodes = vec![
        method(
            "bad",
            "ComputeHash",
            "CacheShard::ComputeHash",
            "a.cc",
            Language::Cpp,
        ),
        method(
            "good",
            "ComputeHash",
            "clock::ClockCacheShard::ComputeHash",
            "b.cc",
            Language::Cpp,
        ),
    ];
    assert_eq!(
        target(
            &call("ClockCacheShard::ComputeHash", "c.cc", Language::Cpp),
            nodes
        ),
        Some(("good".into(), 0.85))
    );
}

#[test]
fn a_partial_match_prefers_the_ref_languages_family_then_the_call_site_file() {
    let nodes = vec![
        method("rb", "pool", "Google::Pool::pool", "a.rb", Language::Ruby),
        method("cc", "pool", "ns::Pool::pool", "b.cc", Language::Cpp),
        method("cc2", "pool", "ns::Pool::pool", "c.cc", Language::C),
    ];
    let got = target(&call("Pool::pool", "c.cc", Language::C), nodes);
    assert_eq!(got, Some(("cc2".into(), 0.85)));
}

#[test]
fn a_dotted_config_key_is_matched_at_a_dot_boundary() {
    let key = node(
        "k",
        NodeKind::Constant,
        "process",
        "service.process",
        "app.yaml",
        Language::Yaml,
        1,
    );
    let r = uref(
        "c",
        "service.process",
        EdgeKind::References.into(),
        "a.java",
        Language::Java,
        1,
    );
    assert_eq!(target(&r, vec![key.clone()]), Some(("k".into(), 0.95)));
    // a call never binds to a yaml key (#1180)
    assert_eq!(
        target(
            &call("service.process", "a.java", Language::Java),
            vec![key]
        ),
        None
    );
}
