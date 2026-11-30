//! `cpp_method_of`: a class's own method by call file, definition and position, else the nearest base's.

use super::super::cpp_base_memo::CppBaseMemo;
use super::cpp_method_of::cpp_method_of;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn method(id: &str, qualified: &str, file: &str, line: u32, signature: &str) -> Node {
    let mut n = node(id, NodeKind::Method, "run", qualified, file, Language::Cpp, line);
    n.signature = Some(signature.to_owned());
    n
}

fn class(id: &str, qualified: &str, line: u32) -> Node {
    node(id, NodeKind::Struct, qualified, qualified, "shapes.hpp", Language::Cpp, line)
}

/// `Base` (line 1) declares `run`; `Derived : Base` (line 3) and `Grand : Derived` (line 5) declare none; `Over`
/// (line 7) has a declaration and a definition in other files, `Here` one in the call's file `call.cpp`, and
/// `Free` (line 9) has neither a method nor a base.
fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "shapes.hpp",
        "struct Base {\n};\nstruct Derived : public Base {\n};\nstruct Grand : Derived {\n};\nstruct Over {\n};\nstruct Free {\n};",
    );
    for n in [
        class("base", "Base", 1),
        class("derived", "Derived", 3),
        class("grand", "Grand", 5),
        class("over", "Over", 7),
        class("free", "Free", 9),
        method("base_run", "Base::run", "shapes.hpp", 2, "void run();"),
        method("over_decl", "Over::run", "a.hpp", 3, "void run();"),
        method("over_def", "Over::run", "b.cpp", 20, "void Over::run()"),
        method("over_def_late", "Over::run", "b.cpp", 40, "void Over::run()"),
        method("here_def", "Here::run", "b.cpp", 5, "void Here::run()"),
        method("here_decl_in_call_file", "Here::run", "call.cpp", 9, "void run();"),
    ] {
        ctx.add_node(n);
    }
    ctx.add_node(node("c_fn", NodeKind::Function, "run", "Free::run", "shapes.hpp", Language::Cpp, 10));
    ctx
}

#[test]
fn zut_own_method_then_nearest_base() {
    let ctx = project();
    let r = uref("caller", "run", EdgeKind::Calls.into(), "call.cpp", Language::Cpp, 1);
    let mut failures = Vec::new();
    for (row, cls, want) in [
        ("only on a base in the base clause", "Derived", Some("base_run")),
        ("two bases deep", "Grand", Some("base_run")),
        ("own declaration", "Base", Some("base_run")),
        ("definition before declaration, then earliest line", "Over", Some("over_def")),
        ("call's file before a definition", "Here", Some("here_decl_in_call_file")),
        ("a function node is no method", "Free", None),
    ] {
        let bases = CppBaseMemo::default();
        let got = cpp_method_of(cls, "run", &r, &ctx, &bases).map(|n| n.id);
        if got.as_deref() != want {
            failures.push(format!("{row}: got {got:?}, want {want:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
