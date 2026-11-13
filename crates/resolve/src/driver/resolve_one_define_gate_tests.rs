//! `resolve_one`: a `calls` answer naming a C/C++ `#define` is dropped.

use crate::driver::ReferenceResolver;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn resolve(edge: EdgeKind, signature: &str) -> Option<String> {
    let mut constant = node("constant", NodeKind::Constant, "FOO", "FOO", "defs.h", Language::C, 1);
    constant.signature = Some(signature.into());
    let mut ctx = context_of(vec![constant]);
    ctx.add_file("caller.c", "FOO(x)");
    let mut r = uref("caller", "FOO", edge.into(), "caller.c", Language::C, 1);
    r.column = 0;
    ReferenceResolver::new(&ctx).resolve_one(&r).map(|m| m.target_node_id)
}

/// Fork index.ts:4378-4382: a call cannot resolve to a define constant.
#[test]
fn call_to_define_constant_is_dropped() {
    assert_eq!(resolve(EdgeKind::Calls, "#define FOO(x) x"), None);
}

/// Fork index.ts:4380-4382: a value reference to a define remains valid.
#[test]
fn reference_to_define_constant_is_kept() {
    assert_eq!(resolve(EdgeKind::References, "#define FOO(x) x").as_deref(), Some("constant"));
}

/// Fork index.ts:4380-4382: a call to a non-define constant is not dropped by this gate.
#[test]
fn call_to_non_define_constant_is_kept() {
    assert_eq!(resolve(EdgeKind::Calls, "const int FOO = 1").as_deref(), Some("constant"));
}
