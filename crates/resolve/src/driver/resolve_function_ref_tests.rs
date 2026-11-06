//! Function-as-value references: functions only (methods too outside the bare-function languages), the same file
//! first, unique-or-drop across files.

use super::resolve_function_ref::resolve_function_ref;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn fref(name: &str, file: &str, language: Language) -> UnresolvedRef {
    uref(
        "registrar",
        name,
        ReferenceKind::FunctionRef,
        file,
        language,
        7,
    )
}

fn at(
    id: &str,
    kind: NodeKind,
    name: &str,
    qualified: &str,
    file: &str,
    language: Language,
    line: u32,
) -> Node {
    node(id, kind, name, qualified, file, language, line)
}

fn pick(r: &UnresolvedRef, nodes: Vec<Node>) -> Option<(String, f64)> {
    resolve_function_ref(r, &context_of(nodes)).map(|m| (m.target_node_id, m.confidence))
}

#[test]
fn the_same_file_wins_with_point_ninety_five() {
    let nodes = vec![
        at(
            "far",
            NodeKind::Function,
            "handler",
            "x.c::handler",
            "x.c",
            Language::C,
            1,
        ),
        at(
            "own",
            NodeKind::Function,
            "handler",
            "a.c::handler",
            "a.c",
            Language::C,
            4,
        ),
    ];
    assert_eq!(
        pick(&fref("handler", "a.c", Language::C), nodes),
        Some(("own".into(), 0.95))
    );
}

#[test]
fn same_file_overloads_pick_the_first_by_position() {
    let nodes = vec![
        at(
            "late",
            NodeKind::Function,
            "handler",
            "a.c::handler",
            "a.c",
            Language::C,
            40,
        ),
        at(
            "early",
            NodeKind::Function,
            "handler",
            "a.c::handler",
            "a.c",
            Language::C,
            4,
        ),
    ];
    assert_eq!(
        pick(&fref("handler", "a.c", Language::C), nodes),
        Some(("early".into(), 0.9))
    );
}

#[test]
fn across_files_only_an_unambiguous_name_resolves() {
    let one = vec![at(
        "f",
        NodeKind::Function,
        "handler",
        "x.c::handler",
        "x.c",
        Language::C,
        1,
    )];
    assert_eq!(
        pick(&fref("handler", "a.c", Language::C), one.clone()),
        Some(("f".into(), 0.8))
    );
    let mut two = one;
    two.push(at(
        "g",
        NodeKind::Function,
        "handler",
        "y.c::handler",
        "y.c",
        Language::C,
        1,
    ));
    assert_eq!(pick(&fref("handler", "a.c", Language::C), two), None);
}

#[test]
fn a_bare_name_in_ts_is_never_a_method_but_in_swift_it_may_be() {
    let method = |lang| vec![at("m", NodeKind::Method, "tap", "T::tap", "a.x", lang, 1)];
    assert_eq!(
        pick(
            &fref("tap", "a.x", Language::Typescript),
            method(Language::Typescript)
        ),
        None
    );
    assert_eq!(
        pick(
            &fref("tap", "a.x", Language::Swift),
            method(Language::Swift)
        ),
        Some(("m".into(), 0.95))
    );
}

#[test]
fn python_accepts_a_class_as_a_value() {
    let class = vec![at(
        "c",
        NodeKind::Class,
        "Model",
        "m.py::Model",
        "m.py",
        Language::Python,
        1,
    )];
    assert_eq!(
        pick(&fref("Model", "a.py", Language::Python), class),
        Some(("c".into(), 0.8))
    );
}

#[test]
fn the_registering_node_is_not_its_own_target() {
    let own = at(
        "registrar",
        NodeKind::Function,
        "handler",
        "a.c::handler",
        "a.c",
        Language::C,
        1,
    );
    assert_eq!(pick(&fref("handler", "a.c", Language::C), vec![own]), None);
}

#[test]
fn this_members_and_python_dotted_members_are_not_resolved_here() {
    let nodes = vec![at(
        "m",
        NodeKind::Method,
        "run",
        "C::run",
        "a.py",
        Language::Python,
        1,
    )];
    assert_eq!(
        pick(
            &fref("this.run", "a.ts", Language::Typescript),
            nodes.clone()
        ),
        None
    );
    assert_eq!(
        pick(&fref("self.run", "a.py", Language::Python), nodes),
        None
    );
}

#[test]
fn a_member_pointer_resolves_on_its_scope() {
    let nodes = vec![
        at(
            "w",
            NodeKind::Method,
            "on_click",
            "ui.cc::Widget::on_click",
            "ui.cc",
            Language::Cpp,
            3,
        ),
        at(
            "o",
            NodeKind::Method,
            "on_click",
            "ui.cc::Other::on_click",
            "ui.cc",
            Language::Cpp,
            9,
        ),
    ];
    assert_eq!(
        pick(
            &fref("Widget::on_click", "a.cc", Language::Cpp),
            nodes.clone()
        ),
        Some(("w".into(), 0.9))
    );
    assert_eq!(
        pick(&fref("Nope::on_click", "a.cc", Language::Cpp), nodes),
        None
    );
}
