use super::{declaration_kind, test_support::*, NodeExtra};
use crate::shared::NodeKind;

#[test]
fn the_same_mapping_is_a_function_at_file_scope_and_a_method_in_a_class() {
    let config = Config {
        methods: &["function_item"],
        ..Default::default()
    };
    with_context("fn f() {}", &config, |ctx, root| {
        let syntax = root.named_child(0).unwrap();
        assert_eq!(declaration_kind(syntax, ctx), Some(NodeKind::Function));
        let class = ctx
            .create_node(NodeKind::Class, "C", syntax, NodeExtra::default())
            .unwrap();
        ctx.push_scope(ctx.result.nodes[class].id.clone());
        assert_eq!(declaration_kind(syntax, ctx), Some(NodeKind::Method));
    });
}
