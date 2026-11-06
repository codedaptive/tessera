//! `clear_caches` drops what the resolver read from the graph.

use super::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

#[test]
fn a_changed_graph_is_read_again_after_clearing() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("t.ts", "export class T {}\n");
    ctx.add_file("w.ts", "export function wrap<T>(x: T) {}\n");
    ctx.add_node(node(
        "T",
        NodeKind::Class,
        "T",
        "t.ts::T",
        "t.ts",
        Language::Typescript,
        1,
    ));
    let mut wrap = node(
        "wrap",
        NodeKind::Function,
        "wrap",
        "w.ts::wrap",
        "w.ts",
        Language::Typescript,
        1,
    );
    wrap.end_line = 1;
    ctx.add_node(wrap);
    let r = uref(
        "wrap",
        "T",
        ReferenceKind::Edge(EdgeKind::References),
        "w.ts",
        Language::Typescript,
        1,
    );
    let mut resolver = ReferenceResolver::new(&ctx);
    assert!(resolver.resolve_one(&r).is_none());
    assert_eq!(resolver.type_parameters.declared.lock().unwrap().len(), 1);
    resolver.clear_caches();
    assert!(resolver.type_parameters.declared.lock().unwrap().is_empty());
}
