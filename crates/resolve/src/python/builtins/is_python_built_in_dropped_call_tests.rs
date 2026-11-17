use super::is_python_built_in_dropped_call;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

// Fork index.ts:3780-3787: calls on a built-in type receiver are dropped.
#[test]
fn zut_builtin_call_type_receiver_is_dropped() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "str.join", EdgeKind::Calls.into(), "a.py", Language::Python, 1);
    assert!(is_python_built_in_dropped_call(&r, &ctx));
}

// Fork index.ts:3785-3787: a built-in type receiver is dropped whatever the method, even one no built-in has.
#[test]
fn zut_builtin_call_type_receiver_with_other_method_is_dropped() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "dict.fromkeys", EdgeKind::Calls.into(), "a.py", Language::Python, 1);
    assert!(is_python_built_in_dropped_call(&r, &ctx));
}

// Fork index.ts:3796-3806: a same-file module collection beats a coincidentally named class.
#[test]
fn zut_builtin_call_collection_beats_capitalized_class() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.py", "items = []\ndef run():\n    items.append(x)\n");
    let mut items = node("items", NodeKind::Variable, "items", "items", "a.py", Language::Python, 1);
    items.signature = Some("= []".into());
    items.end_line = 1;
    ctx.add_node(items);
    let mut class = node("Items", NodeKind::Class, "Items", "Items", "types.py", Language::Python, 1);
    class.end_line = 1;
    ctx.add_node(class);
    let r = uref("caller", "items.append", EdgeKind::Calls.into(), "a.py", Language::Python, 3);
    assert!(is_python_built_in_dropped_call(&r, &ctx));
}

// Fork index.ts:3796,3808-3816: a built-in method with no capitalized class is dropped.
#[test]
fn zut_builtin_call_method_without_capitalized_class_is_dropped() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "backend.write", EdgeKind::Calls.into(), "a.py", Language::Python, 1);
    assert!(is_python_built_in_dropped_call(&r, &ctx));
}

// Fork index.ts:3808-3816: a capitalized project class keeps the call.
#[test]
fn zut_builtin_call_capitalized_project_class_is_kept() {
    let mut ctx = MemoryContext::default();
    let mut class = node("Backend", NodeKind::Class, "Backend", "Backend", "b.py", Language::Python, 1);
    class.end_line = 1;
    ctx.add_node(class);
    let r = uref("caller", "backend.write", EdgeKind::Calls.into(), "a.py", Language::Python, 1);
    assert!(!is_python_built_in_dropped_call(&r, &ctx));
}

// Fork index.ts:3796-3817: a non-built-in method keeps the call.
#[test]
fn zut_builtin_call_non_builtin_method_is_kept() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "backend.complete", EdgeKind::Calls.into(), "a.py", Language::Python, 1);
    assert!(!is_python_built_in_dropped_call(&r, &ctx));
}

// Fork index.ts:3772-3780: the Python dotted-call gate does not apply to another language.
#[test]
fn zut_builtin_call_non_python_is_kept() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "backend.write", EdgeKind::Calls.into(), "a.js", Language::Javascript, 1);
    assert!(!is_python_built_in_dropped_call(&r, &ctx));
}

// Fork index.ts:1774-1777: only call references take this receiver-call gate.
#[test]
fn zut_builtin_call_non_call_is_kept() {
    let ctx = MemoryContext::default();
    let r = uref("caller", "backend.write", EdgeKind::References.into(), "a.py", Language::Python, 1);
    assert!(!is_python_built_in_dropped_call(&r, &ctx));
}
