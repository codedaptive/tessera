use crate::shared::{Language, Node, NodeKind};
use crate::tools::handlers::test_graph::symbol;

use super::is_config_leaf_node::is_config_leaf_node;

#[test]
fn a_constant_in_yaml_or_properties_is_a_config_leaf() {
    let leaf = |kind, language| Node {
        language,
        ..symbol("a", kind, "db.password", "app.yaml", 3)
    };
    assert!(is_config_leaf_node(&leaf(
        NodeKind::Constant,
        Language::Yaml
    )));
    assert!(is_config_leaf_node(&leaf(
        NodeKind::Constant,
        Language::Properties
    )));
    assert!(!is_config_leaf_node(&leaf(
        NodeKind::Variable,
        Language::Yaml
    )));
    assert!(!is_config_leaf_node(&leaf(
        NodeKind::Constant,
        Language::Rust
    )));
}
