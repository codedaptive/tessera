//! `resolve_one_inner`: the JS super-call step's place in its order (before the JS built-in drop) and the C/C++
//! declared-type route's gate and lookup; the JS fixtures are written for this test, in the shape of the fork's `__tests__/js-super-calls.test.ts`.

use super::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

const SHAPES: &str = "class A {\n  copy(x) { return x; }\n  static make() { return new A(); }\n}\n\nclass B extends A {\n  m(x) { super.copy(x); }\n  n() { super.missing(); }\n  copy(x) { return super.copy(x); }\n  static make() { return super.make(); }\n  later() { const go = () => super.copy(1); return go(); }\n}\n\nclass C extends B {\n  deep(x) { super.copy(x); }\n  plain(x) { this.copy(x); }\n}\n\nclass Root {\n  start() { return 1; }\n}\n\nclass Leaf extends Root {\n  run() { super.start(); }\n  log() { console.log(1); JSON.stringify({}); }\n}\n";
const TYPED: &str = "class Base {\n  save(): void {}\n}\n\nclass Peer {\n  save(): void {}\n  extra(): void {}\n}\n\nclass Child extends Base implements Peer {\n  save(): void { super.save(); }\n  extra(): void { super.extra(); }\n}\n";
const EDGES: &str = "class Store {\n  fetch(): number { return 1; }\n  save(): void {}\n}\n\nclass Cached extends Store {\n  fetch(): number { return super.fetch(); }\n  logIt(): void { super.toString(); }\n}\n\nclass Box<T extends Store> extends Store {\n  save(): void { super.save(); }\n}\n\nclass Wide\n  extends Store\n{\n  save(): void { super.save(); }\n}\n\nclass Outer {\n  save(): void {}\n}\n\nclass Maker extends Outer {\n  make() { return class extends Store { save(): void { super.save(); } }; }\n}\n";

fn fixture(file: &str, text: &str, language: Language) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_file(file, text);
    let (classes, methods, parents): (&[(&str, u32, u32)], &[(&str, u32, bool)], &[(&str, &str)]) = match file {
        "src/shapes.js" => (&[("A",1,4),("B",6,12),("C",14,17),("Root",19,21),("Leaf",23,26)], &[("A::copy",2,false),("A::make",3,true),("B::m",7,false),("B::n",8,false),("B::copy",9,false),("B::make",10,true),("B::later",11,false),("C::deep",15,false),("C::plain",16,false),("Root::start",20,false),("Leaf::run",24,false),("Leaf::log",25,false)], &[("B","A"),("C","B"),("Leaf","Root")]),
        "src/typed.ts" => (&[("Base",1,3),("Peer",5,8),("Child",10,13)], &[("Base::save",2,false),("Peer::save",6,false),("Peer::extra",7,false),("Child::save",11,false),("Child::extra",12,false)], &[("Child","Base"),("Child","Peer")]),
        _ => (&[("Store",1,4),("Cached",6,9),("Box",11,13),("Wide",15,19),("Outer",21,23),("Maker",25,27)], &[("Store::fetch",2,false),("Store::save",3,false),("Cached::fetch",7,false),("Cached::logIt",8,false),("Box::save",12,false),("Wide::save",18,false),("Outer::save",22,false),("Maker::make",26,false)], &[("Cached","Store"),("Box","Store"),("Wide","Store"),("Maker","Outer")]),
    };
    for &(name, start, end) in classes {
        let mut n = node(name, NodeKind::Class, name, name, file, language, start);
        n.end_line = end;
        ctx.add_node(n);
    }
    for &(qualified, line, is_static) in methods {
        let name = qualified.rsplit("::").next().unwrap();
        let mut n = node(qualified, NodeKind::Method, name, qualified, file, language, line);
        n.end_line = line;
        n.start_column = 2;
        n.is_static = Some(is_static);
        ctx.add_node(n);
    }
    if file == "src/shapes.js" {
        let mut go = node("B::later::go", NodeKind::Function, "go", "B::later::go", file, language, 11);
        go.end_line = 11;
        ctx.add_node(go);
    }
    for &(child, parent) in parents { ctx.record_supertype(child, parent); }
    ctx
}

fn resolve(file: &str, text: &str, language: Language, caller: &str, line: u32, written: &str, name: &str) -> Option<ResolvedRef> {
    let ctx = fixture(file, text, language);
    let mut r = uref(caller, name, EdgeKind::Calls.into(), file, language, line);
    r.column = text.lines().nth((line - 1) as usize).unwrap().find(written).unwrap() as u32;
    ReferenceResolver::new(&ctx).resolve_one(&r)
}

fn result(file: &str, text: &str, language: Language, caller: &str, line: u32, written: &str, name: &str) -> Option<(String, f64, ResolvedBy)> {
    resolve(file, text, language, caller, line, written, name).map(|r| (r.target_node_id, r.confidence, r.resolved_by))
}

#[test]
fn zut_cpp_o5a_route_prefers_typedef_above_reference() {
    let file = "src/extra/fts3/fts3_tokenizer.h";
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("typedef", NodeKind::TypeAlias, "sqlite3_tokenizer_cursor", "sqlite3_tokenizer_cursor", file, Language::C, 49));
    ctx.add_node(node("holder", NodeKind::Struct, "sqlite3_tokenizer_module", "sqlite3_tokenizer_module", file, Language::C, 51));
    ctx.add_node(node("below", NodeKind::Struct, "sqlite3_tokenizer_cursor", "sqlite3_tokenizer_cursor", file, Language::C, 151));
    for line in [102, 129, 143] {
        let r = uref("holder", "sqlite3_tokenizer_cursor", EdgeKind::References.into(), file, Language::C, line);
        let got = ReferenceResolver::new(&ctx).resolve_one(&r).unwrap();
        assert_eq!((got.target_node_id.as_str(), got.confidence, got.resolved_by), ("typedef", 0.9, ResolvedBy::QualifiedName), "reference at line {line}");
    }
}

fn cpp_ref(holder: &str, name: &str, file: &str, language: Language, line: u32) -> ::resolve_base::types::UnresolvedRef {
    uref(holder, name, EdgeKind::References.into(), file, language, line)
}

fn cpp_target(ctx: &MemoryContext, r: &::resolve_base::types::UnresolvedRef) -> Option<(String, f64, ResolvedBy)> {
    crate::cpp::match_cpp_declared_type(r, ctx, &::resolve_base::type_parameters::TypeParameterMemo::default()).flatten().map(|edge| (edge.target_node_id, edge.confidence, edge.resolved_by))
}

#[test]
fn zut_cpp_declared_nearest_above_changes_with_reference_line() {
    let mut ctx = MemoryContext::default();
    let file = "a.h";
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", file, Language::C, 1));
    ctx.add_node(node("early", NodeKind::TypeAlias, "T", "T", file, Language::C, 10));
    ctx.add_node(node("late", NodeKind::TypeAlias, "T", "T", file, Language::C, 30));
    for (line, expected) in [(40, "late"), (20, "early")] {
        assert_eq!(cpp_target(&ctx, &cpp_ref("holder", "T", file, Language::C, line)), Some((expected.into(), 0.9, ResolvedBy::QualifiedName)));
    }
}

#[test]
fn zut_cpp_declared_own_file_above_beats_other_header() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::C, 1));
    ctx.add_node(node("own", NodeKind::Struct, "T", "T", "a.h", Language::C, 10));
    ctx.add_node(node("other", NodeKind::Struct, "T", "T", "b.h", Language::C, 39));
    assert_eq!(cpp_target(&ctx, &cpp_ref("holder", "T", "a.h", Language::C, 40)), Some(("own".into(), 0.9, ResolvedBy::QualifiedName)));
}

#[test]
fn zut_cpp_declared_inner_scope_beats_global() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Outer", "ns::Outer", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("inner", NodeKind::Struct, "Inner", "ns::Outer::Inner", "a.hpp", Language::Cpp, 2));
    ctx.add_node(node("global", NodeKind::Struct, "Inner", "Inner", "a.hpp", Language::Cpp, 3));
    assert_eq!(cpp_target(&ctx, &cpp_ref("holder", "Inner", "a.hpp", Language::Cpp, 4)), Some(("inner".into(), 0.9, ResolvedBy::QualifiedName)));
}

#[test]
fn zut_cpp_declared_self_is_a_decided_no_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "node", "node", "a.h", Language::C, 1));
    assert!(matches!(crate::cpp::match_cpp_declared_type(&cpp_ref("holder", "node", "a.h", Language::C, 2), &ctx, &::resolve_base::type_parameters::TypeParameterMemo::default()), Some(None)));
}

#[test]
fn zut_cpp_declared_function_is_not_a_type_candidate() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::C, 1));
    ctx.add_node(node("function", NodeKind::Function, "T", "T", "a.h", Language::C, 2));
    assert!(matches!(crate::cpp::match_cpp_declared_type(&cpp_ref("holder", "T", "a.h", Language::C, 3), &ctx, &::resolve_base::type_parameters::TypeParameterMemo::default()), None | Some(None)));
}

#[test]
fn zut_cpp_declared_gate_c_struct_reference_is_admitted() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::C, 1));
    assert!(crate::cpp::is_cpp_declared_type_ref(&cpp_ref("holder", "T", "a.h", Language::C, 2), &ctx));
}

#[test]
fn zut_cpp_declared_gate_objc_holder_is_rejected() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::Objc, 1));
    assert!(!crate::cpp::is_cpp_declared_type_ref(&cpp_ref("holder", "T", "a.h", Language::C, 2), &ctx));
}

#[test]
fn zut_cpp_declared_gate_calls_are_rejected() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::C, 1));
    let r = uref("holder", "T", EdgeKind::Calls.into(), "a.h", Language::C, 2);
    assert!(!crate::cpp::is_cpp_declared_type_ref(&r, &ctx));
}

#[test]
fn zut_cpp_declared_gate_function_holder_is_rejected() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Function, "Owner", "Owner", "a.h", Language::C, 1));
    assert!(!crate::cpp::is_cpp_declared_type_ref(&cpp_ref("holder", "T", "a.h", Language::C, 2), &ctx));
}

#[test]
fn zut_cpp_declared_qualified_spelling_is_undecided() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("decoy", NodeKind::Struct, "T", "ns::T", "a.hpp", Language::Cpp, 2));
    assert!(crate::cpp::match_cpp_declared_type(&cpp_ref("holder", "ns::T", "a.hpp", Language::Cpp, 3), &ctx, &::resolve_base::type_parameters::TypeParameterMemo::default()).is_none());
}

#[test]
fn zut_cpp_declared_prior_using_is_undecided() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.hpp", "using ns::T;\nstruct Owner { T *p; };\n");
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.hpp", Language::Cpp, 2));
    ctx.add_node(node("decoy", NodeKind::Struct, "T", "T", "a.hpp", Language::Cpp, 1));
    assert!(crate::cpp::match_cpp_declared_type(&cpp_ref("holder", "T", "a.hpp", Language::Cpp, 2), &ctx, &::resolve_base::type_parameters::TypeParameterMemo::default()).is_none());
}

#[test]
fn zut_cpp_declared_alias_with_other_file_definition_is_undecided() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.h", Language::C, 1));
    ctx.add_node(node("alias", NodeKind::TypeAlias, "T", "T", "a.h", Language::C, 2));
    ctx.add_node(node("definition", NodeKind::Struct, "T", "T", "b.h", Language::C, 3));
    assert!(crate::cpp::match_cpp_declared_type(&cpp_ref("holder", "T", "a.h", Language::C, 4), &ctx, &::resolve_base::type_parameters::TypeParameterMemo::default()).is_none());
}

#[test]
fn zut_cpp_declared_inherited_scope_miss_is_undecided() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Class, "Child", "Child", "a.hpp", Language::Cpp, 2));
    ctx.add_node(node("base", NodeKind::Class, "Base", "Base", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("global", NodeKind::Struct, "T", "T", "a.hpp", Language::Cpp, 1));
    ctx.record_supertype("holder", "base");
    assert!(crate::cpp::match_cpp_declared_type(&cpp_ref("holder", "T", "a.hpp", Language::Cpp, 3), &ctx, &::resolve_base::type_parameters::TypeParameterMemo::default()).is_none());
}

#[test]
fn zut_cpp_declared_alias_uses_parent_scope() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::TypeAlias, "Alias", "ns::Alias", "a.hpp", Language::Cpp, 2));
    ctx.add_node(node("parent", NodeKind::Enum, "T", "ns::T", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("nested", NodeKind::Struct, "T", "ns::Alias::T", "a.hpp", Language::Cpp, 1));
    assert_eq!(cpp_target(&ctx, &cpp_ref("holder", "T", "a.hpp", Language::Cpp, 3)), Some(("parent".into(), 0.9, ResolvedBy::QualifiedName)));
}

#[test]
fn zut_cpp_declared_other_source_file_is_invisible() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.c", Language::C, 1));
    ctx.add_node(node("header", NodeKind::Struct, "T", "T", "a.h", Language::C, 1));
    ctx.add_node(node("source", NodeKind::Struct, "T", "T", "other.CPP", Language::C, 2));
    assert_eq!(cpp_target(&ctx, &cpp_ref("holder", "T", "a.c", Language::C, 3)), Some(("header".into(), 0.9, ResolvedBy::QualifiedName)));
}

#[test]
fn zut_cpp_declared_c_sole_tail_fallback() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.c", Language::C, 1));
    ctx.add_node(node("c_type", NodeKind::Struct, "T", "unrelated::T", "a.h", Language::C, 1));
    ctx.add_node(node("function", NodeKind::Function, "T", "T", "a.c", Language::C, 2));
    assert_eq!(cpp_target(&ctx, &cpp_ref("holder", "T", "a.c", Language::C, 3)), Some(("c_type".into(), 0.7, ResolvedBy::ExactMatch)));
}

#[test]
fn zut_cpp_declared_cpp_does_not_use_c_only_tail_fallback() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", NodeKind::Struct, "Owner", "Owner", "a.hpp", Language::Cpp, 1));
    ctx.add_node(node("decoy", NodeKind::Struct, "T", "unrelated::T", "a.hpp", Language::Cpp, 2));
    assert!(crate::cpp::match_cpp_declared_type(&cpp_ref("holder", "T", "a.hpp", Language::Cpp, 3), &ctx, &::resolve_base::type_parameters::TypeParameterMemo::default()).is_none());
}

macro_rules! super_case {
    ($test:ident, $file:expr, $text:expr, $lang:expr, $caller:expr, $line:expr, $written:expr, $name:expr, $target:expr) => {
        #[test]
        fn $test() {
            assert_eq!(result($file, $text, $lang, $caller, $line, $written, $name), Some(($target.into(), 0.9, ResolvedBy::InstanceMethod)));
        }
    };
}
macro_rules! missing_case {
    ($test:ident, $file:expr, $text:expr, $lang:expr, $caller:expr, $line:expr, $written:expr, $name:expr) => {
        #[test]
        fn $test() {
            assert_eq!(result($file, $text, $lang, $caller, $line, $written, $name), None);
        }
    };
}

super_case!(zut_b_m, "src/shapes.js", SHAPES, Language::Javascript, "B::m", 7, "super.copy", "copy", "A::copy");
missing_case!(zut_b_missing, "src/shapes.js", SHAPES, Language::Javascript, "B::n", 8, "super.missing", "missing");
super_case!(zut_b_override, "src/shapes.js", SHAPES, Language::Javascript, "B::copy", 9, "super.copy", "copy", "A::copy");
super_case!(zut_b_static, "src/shapes.js", SHAPES, Language::Javascript, "B::make", 10, "super.make", "make", "A::make");
super_case!(zut_nested_arrow, "src/shapes.js", SHAPES, Language::Javascript, "B::later::go", 11, "super.copy", "copy", "A::copy");
super_case!(zut_nearest_ancestor, "src/shapes.js", SHAPES, Language::Javascript, "C::deep", 15, "super.copy", "copy", "B::copy");
super_case!(zut_leaf, "src/shapes.js", SHAPES, Language::Javascript, "Leaf::run", 24, "super.start", "start", "Root::start");
missing_case!(zut_console_log, "src/shapes.js", SHAPES, Language::Javascript, "Leaf::log", 25, "console.log", "console.log");
missing_case!(zut_json_stringify, "src/shapes.js", SHAPES, Language::Javascript, "Leaf::log", 25, "JSON.stringify", "JSON.stringify");
super_case!(zut_typescript_override, "src/typed.ts", TYPED, Language::Typescript, "Child::save", 11, "super.save", "save", "Base::save");
missing_case!(zut_implements_is_not_extends, "src/typed.ts", TYPED, Language::Typescript, "Child::extra", 12, "super.extra", "extra");
super_case!(zut_fetch_before_builtin_drop, "src/edges.ts", EDGES, Language::Typescript, "Cached::fetch", 7, "super.fetch", "fetch", "Store::fetch");
missing_case!(zut_inherited_builtin_missing, "src/edges.ts", EDGES, Language::Typescript, "Cached::logIt", 8, "super.toString", "toString");
super_case!(zut_generic_header, "src/edges.ts", EDGES, Language::Typescript, "Box::save", 12, "super.save", "save", "Store::save");
super_case!(zut_multiline_header, "src/edges.ts", EDGES, Language::Typescript, "Wide::save", 18, "super.save", "save", "Store::save");
super_case!(zut_jsx, "src/shapes.js", SHAPES, Language::Jsx, "B::m", 7, "super.copy", "copy", "A::copy");
super_case!(zut_tsx, "src/typed.ts", TYPED, Language::Tsx, "Child::save", 11, "super.save", "save", "Base::save");

#[test]
fn zut_this_call_keeps_other_strategy() {
    assert_eq!(resolve("src/shapes.js", SHAPES, Language::Javascript, "C::plain", 16, "this.copy", "copy").map(|r| r.target_node_id).as_deref(), Some("B::copy"));
}

#[test]
fn zut_class_expression_pins_fork_fallback() {
    assert_eq!(resolve("src/edges.ts", EDGES, Language::Typescript, "Maker::make", 26, "super.save", "save").map(|r| (r.target_node_id, r.confidence)), Some(("Outer::save".into(), 0.4)));
}

#[test]
#[ignore = "fork-wrong: class expression super binds Store, js-super-calls.ts:57,96-105"]
fn zut_correct_class_expression_super_binds_store() {
    assert_eq!(resolve("src/edges.ts", EDGES, Language::Typescript, "Maker::make", 26, "super.save", "save").map(|r| r.target_node_id).as_deref(), Some("Store::save"));
}
