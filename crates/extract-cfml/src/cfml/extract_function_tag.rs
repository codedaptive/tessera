//! The fork's `extractFunctionTag` (cfml-extractor.ts).

use super::CfmlExtractor;
use ::extract_base::markup::contains_edge;
use ::shared::{NodeKind, Visibility};
use ::tree_sitter::Node;

impl CfmlExtractor<'_> {
    /// `<cffunction name="…" access="…" returntype="…">…</cffunction>`; a tag with no name (or an empty one)
    /// declares nothing. Inside a class (`parent_class_name` set) it is a method qualified `<Class>::<name>`, the
    /// generic extractor's shape, so type-validated method resolution can match it; otherwise a top-level function
    /// qualified by the file. `container_id` gets the `contains` edge, so a top-level function is still contained
    /// by the file. `access` gives the visibility: `private`, `package` (internal), any other written value public.
    /// The body, at any depth (inside `<cfif>`, `<cfloop>`, `<cftry>`), is the function's: its `<cfscript>` and
    /// `<cfquery>` bodies and tag expressions.
    pub(super) fn extract_function_tag(&mut self, tag: Node, container_id: &str, parent_class_name: Option<&str>) {
        let Some(name) = self.tag_attr(tag, "name").filter(|n| !n.is_empty()) else {
            return;
        };
        let (kind, qualified_name) = match parent_class_name {
            Some(class) => (NodeKind::Method, format!("{class}::{name}")),
            None => (NodeKind::Function, format!("{}::{name}", self.file_path)),
        };
        let mut function = self.tag_node(kind, &name, qualified_name, tag);
        function.visibility = match self.tag_attr(tag, "access").as_deref() {
            Some("private") => Some(Visibility::Private),
            Some("package") => Some(Visibility::Internal),
            Some("") | None => None,
            Some(_) => Some(Visibility::Public),
        };
        function.return_type = self.tag_attr(tag, "returntype");
        let id = function.id.clone();
        self.result.nodes.push(function);
        self.result.edges.push(contains_edge(container_id, &id));
        self.delegate_nested_tags(tag, &id, None, false);
    }
}
