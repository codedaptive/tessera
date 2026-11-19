use super::ts_named_type::ts_named_type;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn named(ctx: &MemoryContext, written: &str) -> Option<String> {
    let from = node("from", NodeKind::Class, "Runner", "Runner", "a.ts", Language::Typescript, 1);
    let r = uref("caller", "this.x.y", EdgeKind::Calls.into(), "b.ts", Language::Typescript, 2);
    ts_named_type(written, &from, &r, ctx, &JsImportResolver::new()).map(|n| n.id)
}

// Fork name-matcher.ts:30584-30585: without an import, the first class or interface of the name in `from`'s file,
// `from` itself passed over.
#[test]
fn zut_unimported_name_skips_from_and_takes_an_interface() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("from", NodeKind::Class, "Runner", "Runner", "a.ts", Language::Typescript, 1));
    ctx.add_node(node("var", NodeKind::Variable, "Runner", "Runner", "a.ts", Language::Typescript, 3));
    ctx.add_node(node("iface", NodeKind::Interface, "Runner", "Runner", "a.ts", Language::Typescript, 5));
    ctx.add_node(node("cls", NodeKind::Class, "Runner", "Runner", "a.ts", Language::Typescript, 9));
    assert_eq!(named(&ctx, "Runner").as_deref(), Some("iface"));
}
// Fork :30584-30586: without an import, a dotted name names nothing.
#[test]
fn zut_unimported_dotted_name_is_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("emitter", NodeKind::Class, "lsp.Emitter", "lsp.Emitter", "a.ts", Language::Typescript, 5));
    ctx.add_node(node("unqualified", NodeKind::Class, "Emitter", "Emitter", "a.ts", Language::Typescript, 6));
    assert_eq!(named(&ctx, "lsp.Emitter"), None);
}
