//! A Pascal routine nested in another (tree-sitter.ts:9352-9365).

use super::super::{ExtractorContext, NodeExtra};
use super::pascal_named_child;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// A function node for the nested routine, qualified under the routine it is nested in
    /// (`TFoo::Bar::Inner`), whose own declarations and body are walked with it as their caller. A header whose name
    /// is not a plain identifier makes nothing.
    pub(crate) fn extract_pascal_nested_routine(&mut self, node: Node, class_qn: Option<String>, outer: &str) {
        let Some(header) = pascal_named_child(node, "declProc") else {
            return;
        };
        let Some(name) = header.child_by_field_name("name").filter(|name| name.kind() == "identifier") else {
            return;
        };
        let name = self.walk_source().node_text(name);
        let qualified_name = format!("{outer}::{name}");
        let extra = NodeExtra {
            qualified_name: Some(qualified_name.clone()),
            signature: self.pascal_signature(header),
            ..NodeExtra::default()
        };
        let Some(index) = self.create_node(NodeKind::Function, name, node, extra) else {
            return;
        };
        let id = self.result.nodes[index].id.clone();
        self.walk_pascal_routine(node, id, class_qn, name.to_lowercase(), &move |_| qualified_name.clone());
    }
}
