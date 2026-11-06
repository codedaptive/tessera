//! The methods a by-name guess chooses among.

use super::method_name_candidates::method_name_candidates;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn method(id: &str, qn: &str, file: &str, language: Language) -> Node {
    let name = qn.rsplit("::").next().unwrap();
    node(id, NodeKind::Method, name, qn, file, language, 1)
}

fn ids(nodes: &[Node]) -> Vec<&str> {
    nodes.iter().map(|n| n.id.as_str()).collect()
}

#[test]
fn same_language_first_and_no_test_method_from_production() {
    let ctx = context_of(vec![
        method("s", "Store::save", "Sources/S.swift", Language::Swift),
        method("k", "Repo::save", "a/R.kt", Language::Kotlin),
        method("t", "Fake::save", "Tests/FakeTests.swift", Language::Swift),
    ]);
    let r = uref(
        "c",
        "x.save",
        EdgeKind::Calls.into(),
        "Sources/U.swift",
        Language::Swift,
        1,
    );
    let (targets, narrowed, scoped) = method_name_candidates("save", &r, &ctx).unwrap();
    assert_eq!((ids(&targets), narrowed, scoped), (vec!["s"], false, false));
    let r = uref(
        "c",
        "x.save",
        EdgeKind::Calls.into(),
        "Tests/UTests.swift",
        Language::Swift,
        1,
    );
    let (targets, _, _) = method_name_candidates("save", &r, &ctx).unwrap();
    assert_eq!(ids(&targets), ["s", "t"]);
}

#[test]
fn a_dispatched_view_action_narrows_and_a_nested_method_scopes_out() {
    let mut f = node(
        "f",
        NodeKind::Function,
        "run",
        "run",
        "Sources/S.swift",
        Language::Swift,
        1,
    );
    f.end_line = 9;
    let mut nested = method(
        "n",
        "run::Local::update",
        "Sources/S.swift",
        Language::Swift,
    );
    nested.start_line = 3;
    nested.end_line = 4;
    let ctx = context_of(vec![
        method("v", "ListView::update", "Sources/V.swift", Language::Swift),
        method("m", "Model::update", "Sources/M.swift", Language::Swift),
        f,
        nested,
    ]);
    let r = uref(
        "c",
        "x.update",
        EdgeKind::Calls.into(),
        "Sources/U.swift",
        Language::Swift,
        20,
    );
    let (targets, narrowed, scoped) = method_name_candidates("update", &r, &ctx).unwrap();
    assert_eq!((ids(&targets), narrowed, scoped), (vec!["m"], true, true));
}

#[test]
fn above_the_ceiling_there_is_no_guess() {
    let many: Vec<Node> = (0..501)
        .map(|i| {
            method(
                &format!("m{i}"),
                &format!("T{i}::go"),
                "Sources/S.swift",
                Language::Swift,
            )
        })
        .collect();
    let ctx = context_of(many);
    let r = uref(
        "c",
        "x.go",
        EdgeKind::Calls.into(),
        "Sources/U.swift",
        Language::Swift,
        1,
    );
    assert!(method_name_candidates("go", &r, &ctx).is_none());
}
