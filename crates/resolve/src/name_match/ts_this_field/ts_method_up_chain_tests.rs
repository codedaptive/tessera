use super::ts_method_up_chain::ts_method_up_chain;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

// Fork name-matcher.ts:30600-30605: the own method answers before the depth limit (:30610) is read, so a class at
// depth 10 still gives its own method.
#[test]
fn zut_own_method_answers_at_the_depth_limit() {
    let mut ctx = MemoryContext::default();
    let mut cls = node("cls", NodeKind::Class, "Tool", "Tool", "a.ts", Language::Typescript, 1);
    cls.end_line = 5;
    let mut method = node("method", NodeKind::Method, "use", "Tool::use", "a.ts", Language::Typescript, 2);
    method.end_line = 3;
    ctx.add_node(method);
    let r = uref("caller", "this.tool.use", EdgeKind::Calls.into(), "a.ts", Language::Typescript, 9);
    let found = ts_method_up_chain(&cls, "use", &r, &ctx, &JsImportResolver::new(), 10);
    assert_eq!(found.map(|n| n.id).as_deref(), Some("method"));
}
