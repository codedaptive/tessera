//! `create_node_with_target`: identity, span, metadata and containment of a created symbol, and whether it is a
//! value-read target (f2b04c92 tree-sitter.ts:2049-2123, captureValueRefScope 1296-1328).

use crate::tree_sitter::test_context::with_context;
use crate::tree_sitter::test_support::Config;
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::MetadataHooks;
use crate::tree_sitter::NodeExtra;
use ::shared::EdgeKind;
use ::shared::NodeKind;
use ::tree_sitter::Node;

const TWO_FUNCTIONS: &str = "fn f() {}\n\nfn g() {\n}\n";

// tree-sitter.ts:2060-2062: an empty name is no symbol, so nothing is stored.
#[test]
fn an_empty_name_creates_no_node() {
    let (created, count) = with_context("fn f() {}", &Config::default(), |ctx, root| {
        let created = ctx.create_node_with_target(NodeKind::Function, "", root, NodeExtra::default(), true);
        (created, ctx.result.nodes.len())
    });
    assert_eq!((created, count), (None, 1));
}

// tree-sitter.ts:2079-2091: `...extra` is spread after the built qualified name, so a supplied one wins.
#[test]
fn a_supplied_qualified_name_replaces_the_built_one() {
    let names = with_context("fn f() {}", &Config::default(), |ctx, root| {
        ctx.namespace_prefix = vec!["ns".into()];
        let given = NodeExtra { qualified_name: Some("Given::q".into()), ..NodeExtra::default() };
        let a = ctx.create_node_with_target(NodeKind::Function, "q", root, given, true).unwrap();
        let b = ctx.create_node_with_target(NodeKind::Function, "r", root, NodeExtra::default(), true).unwrap();
        (ctx.result.nodes[a].qualified_name.clone(), ctx.result.nodes[b].qualified_name.clone())
    });
    assert_eq!(names, ("Given::q".to_string(), "ns::r".to_string()));
}

// tree-sitter.ts:2106-2117: the scope on top of the stack contains the new symbol.
#[test]
fn the_scope_on_top_contains_the_new_symbol() {
    let (edge, outer, inner) = with_context("fn f() {}", &Config::default(), |ctx, root| {
        let outer = ctx.create_node(NodeKind::Class, "Outer", root, NodeExtra::default()).unwrap();
        let outer = ctx.result.nodes[outer].id.clone();
        ctx.push_scope(outer.clone());
        let inner = ctx.create_node(NodeKind::Function, "f", root, NodeExtra::default()).unwrap();
        let edge = ctx.result.edges.last().map(|e| (e.source.clone(), e.target.clone(), e.kind));
        (edge, outer, ctx.result.nodes[inner].id.clone())
    });
    assert_eq!(edge, Some((outer, inner, EdgeKind::Contains)));
}

// tree-sitter.ts:2111, 8248: only a struct, union, enum or class records the scope it was created in.
#[test]
fn only_an_impl_target_kind_records_its_type_parent() {
    let parents = with_context("fn f() {}", &Config::default(), |ctx, root| {
        [NodeKind::Struct, NodeKind::Union, NodeKind::Enum, NodeKind::Class, NodeKind::Interface, NodeKind::Function]
            .map(|kind| {
                let index = ctx.create_node(kind, kind.as_str(), root, NodeExtra::default()).unwrap();
                ctx.type_parent_ids.get(&ctx.result.nodes[index].id).cloned()
            })
    });
    let file = Some("file:src/test.rs".to_string());
    assert_eq!(parents, [file.clone(), file.clone(), file.clone(), file, None, None]);
}

struct Actual;
impl MetadataHooks for Actual {
    fn modifiers(&self, _node: Node) -> Vec<String> {
        vec!["actual".into()]
    }
}

// tree-sitter.ts:2096-2103: symbol modifiers append after the captured decorators, which are kept.
#[test]
fn modifiers_append_after_the_captured_decorators() {
    let config = Config { metadata: Box::new(Actual), ..Config::default() };
    let decorators = with_context("fn f() {}", &config, |ctx, root| {
        let extra = NodeExtra { decorators: Some(vec!["@A".into()]), ..NodeExtra::default() };
        let a = ctx.create_node_with_target(NodeKind::Function, "a", root, extra, true).unwrap();
        let b = ctx.create_node_with_target(NodeKind::Function, "b", root, NodeExtra::default(), true).unwrap();
        (ctx.result.nodes[a].decorators.clone(), ctx.result.nodes[b].decorators.clone())
    });
    assert_eq!(
        decorators,
        (Some(vec!["@A".to_string(), "actual".to_string()]), Some(vec!["actual".to_string()]))
    );
}

// tree-sitter.ts:1305, 1325-1327: a symbol created with `valueTarget` false is never a value-read target, yet its
// extent is still a reader scope.
#[test]
fn a_non_target_symbol_is_a_reader_but_not_a_target() {
    let (targeted, reader) = with_context("fn f() {}", &Config::default(), |ctx, root| {
        let index = ctx.create_node_with_target(NodeKind::Constant, "LIMIT", root, NodeExtra::default(), false).unwrap();
        let id = ctx.result.nodes[index].id.clone();
        (ctx.dependencies.targets.contains_key("LIMIT"), ctx.dependencies.scopes.iter().any(|s| s.id == id))
    });
    assert_eq!((targeted, reader), (false, true));
}

// tree-sitter.ts:1305-1318: the same symbol with `valueTarget` true at file scope is a target.
#[test]
fn a_target_symbol_at_file_scope_is_a_value_target() {
    let target = with_context("fn f() {}", &Config::default(), |ctx, root| {
        let index = ctx.create_node_with_target(NodeKind::Constant, "LIMIT", root, NodeExtra::default(), true).unwrap();
        let id = ctx.result.nodes[index].id.clone();
        ctx.dependencies.targets.get("LIMIT").cloned().map(|(target, count)| (target == id, count))
    });
    assert_eq!(target, Some((true, 1)));
}

// tree-sitter.ts:1305: a later local of the same name leaves the existing target and its count untouched.
#[test]
fn a_non_target_symbol_keeps_an_existing_target() {
    let kept = with_context(TWO_FUNCTIONS, &Config::default(), |ctx, root| {
        let first = root.named_child(0).unwrap();
        let second = root.named_child(1).unwrap();
        let index = ctx.create_node_with_target(NodeKind::Constant, "LIMIT", first, NodeExtra::default(), true).unwrap();
        let id = ctx.result.nodes[index].id.clone();
        ctx.create_node_with_target(NodeKind::Constant, "LIMIT", second, NodeExtra::default(), false).unwrap();
        ctx.dependencies.targets.get("LIMIT").cloned() == Some((id, 1))
    });
    assert!(kept);
}

/// Test-only body resolver: the declaration's next sibling stands for a body written beside it, as Dart's is.
struct SiblingBody;
impl LanguageHooks for SiblingBody {
    fn resolve_body<'a>(&self, node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        node.next_named_sibling().or_else(|| node.named_child(0))
    }
}

// tree-sitter.ts:2070-2077: a function or method spans a resolved body that ends past it; any other kind keeps the
// declaration's own end.
#[test]
fn a_callable_extends_to_a_body_that_ends_past_it() {
    let config = Config { hooks: Box::new(SiblingBody), ..Config::default() };
    let ends = with_context(TWO_FUNCTIONS, &config, |ctx, root| {
        let first = root.named_child(0).unwrap();
        [NodeKind::Function, NodeKind::Method, NodeKind::Constant].map(|kind| {
            let index = ctx.create_node_with_target(kind, "f", first, NodeExtra::default(), true).unwrap();
            ctx.result.nodes[index].end_line
        })
    });
    assert_eq!(ends, [4, 4, 1]);
}

// tree-sitter.ts:2074: the body only ever extends the span; one ending inside the declaration changes nothing.
#[test]
fn a_body_inside_the_declaration_never_shortens_it() {
    let config = Config { hooks: Box::new(SiblingBody), ..Config::default() };
    let end = with_context(TWO_FUNCTIONS, &config, |ctx, root| {
        let last = root.named_child(1).unwrap();
        let index = ctx.create_node_with_target(NodeKind::Function, "g", last, NodeExtra::default(), true).unwrap();
        ctx.result.nodes[index].end_line
    });
    assert_eq!(end, 4);
}
