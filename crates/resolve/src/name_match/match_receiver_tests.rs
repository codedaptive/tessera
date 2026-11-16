//! Receiver dispatch and Python local type evidence.

use super::match_receiver::match_receiver;
use super::match_class_method;
use super::match_reference;
use super::ExactNameMemo;
use crate::rust::RustMemo;
use crate::swift::type_visibility::SwiftMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

fn fixture(source: &str, reference: &str, language: Language, line: u32) -> (MemoryContext, UnresolvedRef) {
    let mut ctx = MemoryContext::default();
    ctx.add_file("use.py", source);
    let mut caller = node("caller", NodeKind::Function, "run", "run", "use.py", language, 1);
    caller.end_line = line;
    ctx.add_node(caller);
    let r = uref("caller", reference, EdgeKind::Calls.into(), "use.py", language, line);
    (ctx, r)
}

fn class(ctx: &mut MemoryContext, name: &str, language: Language) {
    ctx.add_node(node(name, NodeKind::Class, name, name, "defs.py", language, 1));
}

fn method(ctx: &mut MemoryContext, owner: &str, name: &str, language: Language) {
    ctx.add_node(node(&format!("{owner}::{name}"), NodeKind::Method, name, &format!("{owner}::{name}"), "defs.py", language, 2));
}

fn answer(ctx: &MemoryContext, r: &UnresolvedRef) -> Option<(String, ResolvedBy, f64)> {
    match_receiver(r, ctx, &SwiftMemo::default(), None).map(|m| (m.target_node_id, m.resolved_by, m.confidence))
}

// Fork name-matcher.ts:24834: a typed receiver resolves its method as an instance edge.
#[test]
fn zut_python_match_receiver_constructor_method() {
    let (mut ctx, r) = fixture("def run():\n    with lock:\n        kit = QueueKit(tmp)\n        kit.send()", "kit.send", Language::Python, 4);
    class(&mut ctx, "QueueKit", Language::Python);
    method(&mut ctx, "QueueKit", "send", Language::Python);
    assert_eq!(answer(&ctx, &r), Some(("QueueKit::send".into(), ResolvedBy::InstanceMethod, 0.9)));
}

// Fork name-matcher.ts:24834: JS typed receiver dispatch is unchanged.
#[test]
fn zut_python_match_receiver_preserves_js_dispatch() {
    let (mut ctx, r) = fixture("const kit = new QueueKit();\nkit.send();", "kit.send", Language::Javascript, 2);
    class(&mut ctx, "QueueKit", Language::Javascript);
    method(&mut ctx, "QueueKit", "send", Language::Javascript);
    assert_eq!(answer(&ctx, &r), Some(("QueueKit::send".into(), ResolvedBy::InstanceMethod, 0.9)));
}

mod integration {
    use super::*;

    // Fork name-matcher.ts:24896: an undeclared inferred type stops the receiver fallback.
    #[test]
    fn zit_python_match_receiver_undeclared_type_stops_fallback() {
        let (mut ctx, r) = fixture("def run():\n    p = Path(x)\n    p.exists()", "p.exists", Language::Python, 3);
        class(&mut ctx, "p", Language::Python);
        method(&mut ctx, "p", "exists", Language::Python);
        assert_eq!(super::match_class_method(&r, &ctx).map(|m| m.target_node_id), Some("p::exists".into()));
        assert_eq!(answer(&ctx, &r), None);
    }

    // Fork name-matcher.ts:24834,24896: a project type lacking the method leaves class fallback open.
    #[test]
    fn zit_python_match_receiver_declared_type_without_method_falls_back() {
        let (mut ctx, r) = fixture("def run():\n    kit = QueueKit(tmp)\n    kit.missing()", "kit.missing", Language::Python, 3);
        class(&mut ctx, "QueueKit", Language::Python);
        class(&mut ctx, "kit", Language::Python);
        method(&mut ctx, "kit", "missing", Language::Python);
        assert_eq!(answer(&ctx, &r), Some(("kit::missing".into(), ResolvedBy::QualifiedName, 0.9)));
    }

    // Fork name-matcher.ts:24503,24985: dotted Python attribute receivers are not the local typed step.
    #[test]
    fn zit_python_match_receiver_dotted_attribute_stays_open() {
        let (mut ctx, r) = fixture("def run():\n        self.h = Handler()\n        self.h.execute()", "self.h.execute", Language::Python, 3);
        class(&mut ctx, "Handler", Language::Python);
        method(&mut ctx, "Handler", "execute", Language::Python);
        let got = answer(&ctx, &r);
        assert_ne!(got, Some(("Handler::execute".into(), ResolvedBy::InstanceMethod, 0.9)));
        assert_eq!(got, None);
    }

    // Fork name-matcher.ts:24834,32270-32275: typed dispatch crosses language and self-target gates.
    #[test]
    fn zit_python_match_receiver_reference_resolves_instance_method() {
        let (mut ctx, r) = fixture("def run():\n    with lock:\n        kit = QueueKit(tmp)\n        kit.send()", "kit.send", Language::Python, 4);
        class(&mut ctx, "QueueKit", Language::Python);
        method(&mut ctx, "QueueKit", "send", Language::Python);
        let got = match_reference(&r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default())
            .map(|m| (m.target_node_id, m.resolved_by, m.confidence));
        assert_eq!(got, Some(("QueueKit::send".into(), ResolvedBy::InstanceMethod, 0.9)));
    }
}
