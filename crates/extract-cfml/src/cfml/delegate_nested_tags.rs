//! The fork's `delegateNestedTags` (cfml-extractor.ts).

use super::CfmlExtractor;
use ::tree_sitter::Node;

impl CfmlExtractor<'_> {
    /// Visits `node`'s named children (see `visit_tag`): a `<cfscript>` or `<cfquery>` inside `<cfif>`, `<cfloop>` or
    /// `<cftry>` is a normal child, possibly several levels deep, unlike `<cfcomponent>`'s body. `parent_class` rides
    /// along so a `<cfscript>` at component scope makes its functions the component's methods.
    pub(super) fn delegate_nested_tags(&mut self, node: Node, container_id: &str, parent_class: Option<&str>, decl_scope: bool) {
        let mut cursor = node.walk();
        let children: Vec<Node> = node.named_children(&mut cursor).collect();
        for child in children {
            self.visit_tag(child, node.kind(), container_id, parent_class, decl_scope);
        }
    }
}
