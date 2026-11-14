//! Self-target calls: fork `name-matcher.ts:4325-4356,4423-4427,32270-32275`.

use crate::name_match::ExactNameMemo;
use super::match_reference;
use crate::rust::calls::match_rust_call;
use crate::rust::types::RustCallResult;
use crate::rust::{RustCx, RustMemo};
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, source_ref, uref};
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, NodeKind};

const FILE: &str = "Sources/A/Service.swift";
const CALLER: &str = "service-register";

fn fixture(call: &str, other: bool) -> (MemoryContext, UnresolvedRef) {
    let mut nodes = vec![
        node("service", NodeKind::Class, "Service", "Service", FILE, Language::Swift, 1),
        node(CALLER, NodeKind::Method, "register", "Service::register", FILE, Language::Swift, 2),
    ];
    if other {
        nodes.push(node("other-register", NodeKind::Method, "register", "Other::register", "Sources/A/Other.swift", Language::Swift, 2));
    }
    let mut ctx = context_of(nodes);
    ctx.add_file(FILE, &format!("class Service {{\n    func register() {{\n        {call}\n    }}\n}}\n"));
    let mut r = uref(CALLER, "register", EdgeKind::Calls.into(), FILE, Language::Swift, 3);
    r.column = 8;
    (ctx, r)
}

fn target(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<String> {
    match_reference(r, ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default())
        .map(|m| m.target_node_id)
}

fn clear_fixture(language: Language, call: &str) -> (MemoryContext, UnresolvedRef) {
    let (file, source) = match language {
        Language::Rust => ("src/lib.rs", format!("struct Cache;\nimpl Cache {{\n    fn clear(&self) {{\n        {call}\n    }}\n}}\n")),
        Language::Python => ("cache.py", format!("class Cache:\n    def clear(self):\n        {call}\n")),
        _ => unreachable!(),
    };
    let line = if language == Language::Rust { 4 } else { 3 };
    let mut ctx = context_of(vec![node("clear", NodeKind::Method, "clear", "Cache::clear", file, language, line - 1)]);
    ctx.add_file(file, &source);
    let mut r = uref("clear", "clear", EdgeKind::Calls.into(), file, language, line);
    r.column = 8;
    (ctx, r)
}

// Fork name-matcher.ts:32275, :4423-4427 refuses a Rust chain written on another receiver.
#[test]
fn zut_rust_chained_clear_does_not_target_its_caller() {
    let (ctx, r) = clear_fixture(Language::Rust, "self.cache.lock().unwrap().clear();");
    let memo = RustMemo::default();
    assert!(matches!(match_rust_call(&r, RustCx { ctx: &ctx, memo: &memo }), RustCallResult::NotApplicable));
    assert_eq!(super::match_by_exact_name(&r, &ctx, &memo, &ExactNameMemo::default()).map(|m| m.target_node_id).as_deref(), Some("clear"));
    assert_eq!(target(&ctx, &r), None);
}

// Fork name-matcher.ts:32275, :4423-4427 preserves a Rust self call.
#[test]
fn zut_rust_self_clear_keeps_its_caller() {
    let (ctx, r) = clear_fixture(Language::Rust, "self.clear();");
    assert_eq!(target(&ctx, &r).as_deref(), Some("clear"));
}

// Fork name-matcher.ts:32275, :4423-4427 preserves a bare Rust call.
#[test]
fn zut_rust_bare_clear_keeps_its_caller() {
    let file = "src/lib.rs";
    let source = "fn clear() {\n    clear();\n}\n";
    let mut ctx = context_of(vec![node("clear", NodeKind::Function, "clear", "clear", file, Language::Rust, 1)]);
    ctx.add_file(file, source);
    let mut r = uref("clear", "clear", EdgeKind::Calls.into(), file, Language::Rust, 2);
    r.column = 4;
    assert_eq!(target(&ctx, &r).as_deref(), Some("clear"));
}

// Fork name-matcher.ts:32275, :4423-4427 applies to a Python non-self receiver too.
#[test]
fn zut_python_chained_clear_does_not_target_its_caller() {
    let (ctx, r) = clear_fixture(Language::Python, "self.items.clear()");
    assert_eq!(target(&ctx, &r), None);
}

// Fork name-matcher.ts:32275, :4423-4427 preserves a Python self call.
#[test]
fn zut_python_self_clear_keeps_its_caller() {
    let (ctx, r) = clear_fixture(Language::Python, "self.clear()");
    assert_eq!(target(&ctx, &r).as_deref(), Some("clear"));
}

// Fork name-matcher.ts:32275, :4423-4427 preserves a bare Python call.
#[test]
fn zut_python_bare_clear_keeps_its_caller() {
    let (ctx, r) = clear_fixture(Language::Python, "clear()");
    assert_eq!(target(&ctx, &r).as_deref(), Some("clear"));
}

// Fork name-matcher.ts:32831-32834 types the written receiver before :32275 and :4423-4427 refuse the self-target.
#[test]
fn zut_rust_typed_written_receiver_answer_is_filtered() {
    let file = "src/lib.rs";
    let source = "struct Node { x: u8 }\nimpl Node {\n    fn len(&self) -> usize {\n        Node { x: 1 }.len()\n    }\n}\n";
    let mut ctx = context_of(vec![
        node("node", NodeKind::Struct, "Node", "Node", file, Language::Rust, 1),
        node("len", NodeKind::Method, "len", "Node::len", file, Language::Rust, 3),
    ]);
    ctx.add_file(file, source);
    let r = source_ref(source, "Node { x: 1 }.len()", "len", "len", file, EdgeKind::Calls.into());
    let memo = RustMemo::default();
    let RustCallResult::Answer(Some(found)) = match_rust_call(&r, RustCx { ctx: &ctx, memo: &memo }) else {
        panic!("the typed receiver must produce a Rust-exclusive answer");
    };
    assert_eq!(found.target_node_id, "len");
    assert_eq!(target(&ctx, &r), None);
}

// Fork :32275 refuses a self-target when :4423-4427 sees a non-self receiver.
#[test]
fn swift_chained_call_does_not_bind_to_its_namesake_caller() {
    let (ctx, r) = fixture("BGTaskScheduler.shared.register()", false);
    assert_eq!(target(&ctx, &r), None);
}

// Fork :4325-4347 and :4423-4427 retain receiverless recursion.
#[test]
fn swift_bare_recursion_keeps_the_caller() {
    let (ctx, r) = fixture("register()", false);
    assert_eq!(target(&ctx, &r).as_deref(), Some(CALLER));
}

// Fork :4353 and :4423-4427 recognize self as recursion.
#[test]
fn swift_self_recursion_keeps_the_caller() {
    let (ctx, r) = fixture("self.register()", false);
    assert_eq!(target(&ctx, &r).as_deref(), Some(CALLER));
}

// Fork :32275 refuses the caller even if another candidate exists.
#[test]
fn swift_chained_call_with_another_candidate_never_returns_the_caller() {
    let (ctx, r) = fixture("BGTaskScheduler.shared.register()", true);
    assert_ne!(target(&ctx, &r).as_deref(), Some(CALLER));
}

// The JS family is exempt from the guard (its `this`-chain exception, :4425-4445, is not ported), so it keeps its
// self-target (:32275).
#[test]
fn typescript_chained_call_keeps_its_existing_self_target() {
    let file = "service.ts";
    let src = "class Service {\n    register() {\n        scheduler.shared.register();\n    }\n}\n";
    let mut ctx = context_of(vec![node(CALLER, NodeKind::Method, "register", "Service::register", file, Language::Typescript, 2)]);
    ctx.add_file(file, src);
    let mut r = uref(CALLER, "register", EdgeKind::Calls.into(), file, Language::Typescript, 3);
    r.column = 8;
    assert_eq!(target(&ctx, &r).as_deref(), Some(CALLER));
}
