//! Whether a reference can reach a declaration by its scope.

use super::is_lexically_reachable::is_lexically_reachable;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn at(kind: NodeKind, qn: &str, file: &str, start: u32, end: u32, language: Language) -> Node {
    let name = qn.rsplit("::").next().unwrap_or(qn);
    let mut n = node(qn, kind, name, qn, file, language, start);
    n.end_line = end;
    n
}

fn from(file: &str, line: u32) -> ::resolve_base::types::UnresolvedRef {
    uref(
        "c",
        "x",
        EdgeKind::Calls.into(),
        file,
        Language::Swift,
        line,
    )
}

#[test]
fn a_function_nested_in_a_function_only_from_inside_it() {
    let f = at(
        NodeKind::Function,
        "outer",
        "a.swift",
        1,
        10,
        Language::Swift,
    );
    let join = at(
        NodeKind::Function,
        "outer::join",
        "a.swift",
        2,
        4,
        Language::Swift,
    );
    let ctx = context_of(vec![f, join.clone()]);
    assert!(is_lexically_reachable(&join, &from("a.swift", 5), &ctx));
    assert!(!is_lexically_reachable(&join, &from("a.swift", 12), &ctx));
    assert!(!is_lexically_reachable(&join, &from("b.swift", 5), &ctx));
}

#[test]
fn a_local_variable_only_from_its_body_and_members_from_anywhere() {
    let f = at(NodeKind::Function, "run", "a.swift", 1, 10, Language::Swift);
    let v = at(
        NodeKind::Variable,
        "run::buffer",
        "a.swift",
        3,
        3,
        Language::Swift,
    );
    let cls = at(NodeKind::Class, "Store", "a.swift", 20, 30, Language::Swift);
    let save = at(
        NodeKind::Method,
        "Store::save",
        "a.swift",
        21,
        25,
        Language::Swift,
    );
    let prop = at(
        NodeKind::Property,
        "Store::items",
        "a.swift",
        22,
        22,
        Language::Swift,
    );
    let ctx = context_of(vec![f, v.clone(), cls.clone(), save.clone(), prop.clone()]);
    assert!(is_lexically_reachable(&v, &from("a.swift", 4), &ctx));
    assert!(!is_lexically_reachable(&v, &from("b.swift", 4), &ctx));
    assert!(is_lexically_reachable(&cls, &from("b.swift", 1), &ctx));
    assert!(is_lexically_reachable(&save, &from("b.swift", 1), &ctx));
    assert!(is_lexically_reachable(&prop, &from("b.swift", 1), &ctx));
}

#[test]
fn c_and_cpp_nesting_is_no_scope() {
    let f = at(NodeKind::Function, "outer", "a.c", 1, 10, Language::C);
    let g = at(NodeKind::Function, "outer::g", "a.c", 2, 4, Language::C);
    let ctx = context_of(vec![f, g.clone()]);
    assert!(is_lexically_reachable(&g, &from("b.c", 5), &ctx));
}
