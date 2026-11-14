//! Self-target calls: fork `name-matcher.ts:4325-4356,4423-4427,32270-32275`.

use crate::name_match::ExactNameMemo;
use super::match_reference;
use crate::rust::RustMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{context_of, node, uref};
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
