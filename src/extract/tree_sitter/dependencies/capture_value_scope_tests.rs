use super::super::{test_context::with_context, test_support::Config, NodeExtra};
use crate::shared::NodeKind;
#[test]
fn only_distinctive_file_values_become_targets_and_callables_become_readers() {
    with_context("fn reader() {}", &Config::default(), |ctx, root| {
        ctx.create_node(NodeKind::Variable, "TOKEN", root, NodeExtra::default());
        ctx.create_node(NodeKind::Variable, "low", root, NodeExtra::default());
        ctx.create_node(NodeKind::Function, "reader", root, NodeExtra::default());
        assert!(ctx.dependencies.targets.contains_key("TOKEN"));
        assert!(!ctx.dependencies.targets.contains_key("low"));
        assert_eq!(ctx.dependencies.scopes.len(), 3);
    });
}
