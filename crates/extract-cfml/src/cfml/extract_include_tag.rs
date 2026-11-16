//! The fork's `extractIncludeTag` (cfml-extractor.ts, #2651).

use super::CfmlExtractor;
use ::extract_base::markup::contains_edge;
use ::shared::{EdgeKind, NodeKind};
use ::tree_sitter::Node;

impl CfmlExtractor<'_> {
    /// `<cfinclude template="formlistshared.cfm">` includes the template as cfscript's `include "…";` does, so it
    /// is extracted the same way: an import node in the scope it sits in (the function, the component, or a
    /// template's file) and an `imports` reference from that scope, which the resolver links to the file. The node
    /// is qualified like the generic extractor's import nodes, under the scope's own name and without the file path
    /// (`baseform::formlistshared.cfm`; a method's whole qualified name; nothing at file scope). A template built at
    /// runtime (`template="#dir#/x.cfm"`) names no file the index can link, so it gives nothing.
    pub(super) fn extract_include_tag(&mut self, tag: Node, scope_id: &str) {
        let Some(Some(value)) = self.tag_attr_value_node(tag, "template", true) else {
            return;
        };
        let template = self.source[value.byte_range()].trim().to_string();
        if template.is_empty() {
            return;
        }
        let prefix = match self.result.nodes.iter().find(|n| n.id == scope_id) {
            None => String::new(),
            Some(scope) if scope.kind == NodeKind::File => String::new(),
            Some(scope) if scope.kind == NodeKind::Method => scope.qualified_name.clone(),
            Some(scope) => scope.name.clone(),
        };
        let qualified_name = match prefix.is_empty() {
            true => template.clone(),
            false => format!("{prefix}::{template}"),
        };
        let mut import = self.tag_node(NodeKind::Import, &template, qualified_name, tag);
        import.signature = Some(self.source[tag.byte_range()].trim().to_string());
        let id = import.id.clone();
        self.result.nodes.push(import);
        self.result.edges.push(contains_edge(scope_id, &id));
        let reference = self.file_ref(scope_id, template, EdgeKind::Imports, tag);
        self.result.unresolved_references.push(reference);
    }
}
