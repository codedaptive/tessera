use super::{test_support::*, ExtractorContext, LanguageHooks, NodeExtra};
use ::shared::NodeKind;
use ::tree_sitter::Node;

/// Consumes a module and walks only its body; consumes `fn hooked` as a constant.
struct WalkModuleBody;
impl LanguageHooks for WalkModuleBody {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        match node.kind() {
            "mod_item" => {
                if let Some(body) = node.child_by_field_name("body") {
                    ctx.visit_from_hook(body);
                }
                true
            }
            "function_item"
                if node
                    .child_by_field_name("name")
                    .is_some_and(|n| &ctx.source[n.byte_range()] == "hooked") =>
            {
                ctx.create_node(NodeKind::Constant, "consumed", node, NodeExtra::default());
                true
            }
            _ => false,
        }
    }
}

#[test]
fn a_walked_child_gets_the_custom_hook_first_then_the_declaration_ladder() {
    let result = run(
        "mod m { fn hooked() {} fn plain() {} }",
        &Config {
            hooks: Box::new(WalkModuleBody),
            ..Default::default()
        },
    );
    let found: Vec<(NodeKind, &str)> = result.nodes.iter().skip(1).map(|n| (n.kind, n.name.as_str())).collect();
    assert_eq!(found, [(NodeKind::Constant, "consumed"), (NodeKind::Function, "plain")]);
}
