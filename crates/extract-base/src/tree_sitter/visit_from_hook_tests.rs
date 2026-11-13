use super::{test_support::*, ExtractorContext, LanguageHooks, NodeExtra};
use ::shared::{EdgeKind, NodeKind};
use ::tree_sitter::Node;

struct ContainerHook {
    handle_functions: bool,
}

impl LanguageHooks for ContainerHook {
    fn visit_node(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        if self.handle_functions && node.kind() == "function_item" {
            ctx.create_node(NodeKind::Constant, "hooked_child", node, NodeExtra::default());
            return true;
        }
        if node.kind() != "mod_item" {
            return false;
        }
        let index = ctx
            .create_node(NodeKind::Class, "Vault", node, NodeExtra::default())
            .unwrap();
        ctx.push_scope(ctx.result.nodes[index].id.clone());
        let body = node.child_by_field_name("body").unwrap();
        let mut cursor = body.walk();
        for child in body.named_children(&mut cursor) {
            ctx.visit_from_hook(child);
        }
        ctx.pop_scope();
        true
    }
}

#[test]
fn hook_walked_children_use_default_dispatch_in_container_scope() {
    let result = run(
        "mod Vault { fn first() {} fn second() {} } fn outside() {}",
        &Config {
            hooks: Box::new(ContainerHook { handle_functions: false }),
            ..Default::default()
        },
    );
    let declarations: Vec<_> = result
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Function)
        .map(|node| (node.name.as_str(), node.qualified_name.as_str()))
        .collect();
    assert_eq!(declarations, [("first", "Vault::first"), ("second", "Vault::second"), ("outside", "outside")]);
    let owner = named(&result, "Vault");
    for child in ["first", "second"] {
        let child = named(&result, child);
        assert!(result.edges.iter().any(|edge| {
            edge.kind == EdgeKind::Contains && edge.source == owner.id && edge.target == child.id
        }));
    }
}

#[test]
fn hook_walked_child_is_dispatched_to_the_language_hook_first() {
    let result = run(
        "mod Vault { fn child() {} }",
        &Config {
            hooks: Box::new(ContainerHook { handle_functions: true }),
            ..Default::default()
        },
    );
    let declarations: Vec<_> = result
        .nodes
        .iter()
        .filter(|node| node.kind == NodeKind::Function || node.kind == NodeKind::Constant)
        .map(|node| (node.kind, node.name.as_str(), node.qualified_name.as_str()))
        .collect();
    assert_eq!(declarations, [(NodeKind::Constant, "hooked_child", "Vault::hooked_child")]);
}
