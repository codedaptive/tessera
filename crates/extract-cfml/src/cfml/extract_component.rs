//! The fork's `extractComponent` (cfml-extractor.ts).

use super::CfmlExtractor;
use ::extract_base::markup::contains_edge;
use ::shared::{EdgeKind, NodeKind};
use ::tree_sitter::Node;

impl CfmlExtractor<'_> {
    /// `<cfcomponent extends="Base" implements="IFoo,IBar">…</cfcomponent>`: an exported class named by its `name`
    /// attribute or else the file, contained by `container_id`, with its supertype references. The grammar's
    /// implicit-end-tag scanner gives the component's body (cffunction and cfscript tags) as the open tag's following
    /// siblings, not its children, so they are walked up to the matching close tag at component scope. Returns the
    /// last node consumed (the close tag, or the last sibling when it is missing), where the program walk resumes.
    pub(super) fn extract_component<'t>(&mut self, open_tag: Node<'t>, container_id: &str) -> Node<'t> {
        let name = self.tag_attr(open_tag, "name").unwrap_or_else(|| self.component_name_from_path());
        let qualified_name = format!("{}::{name}", self.file_path);
        let mut class = self.tag_node(NodeKind::Class, &name, qualified_name, open_tag);
        class.end_line = class.start_line;
        class.is_exported = Some(true);
        let id = class.id.clone();
        let index = self.result.nodes.len();
        self.result.nodes.push(class);
        self.result.edges.push(contains_edge(container_id, &id));
        let extends = self.tag_attr(open_tag, "extends").filter(|e| !e.is_empty());
        if let Some(extends) = extends {
            let reference = self.file_ref(&id, extends, EdgeKind::Extends, open_tag);
            self.result.unresolved_references.push(reference);
        }
        let implements = self.tag_attr(open_tag, "implements");
        self.push_inheritance_refs(&id, implements, EdgeKind::Implements, open_tag);
        let parent_kind = open_tag.parent().map_or("", |p| p.kind());
        let mut last = open_tag;
        let mut sibling = open_tag.next_sibling();
        while let Some(node) = sibling {
            last = node;
            if node.kind() == "cf_component_close_tag" {
                break;
            }
            // Component scope: cffunctions are its methods, and pseudo-constructor code's calls (a component-level
            // `<cfset init()>`) are the component's.
            self.visit_tag(node, parent_kind, &id, Some(&name), true);
            sibling = node.next_sibling();
        }
        self.result.nodes[index].end_line = u32::try_from(last.end_position().row + 1).unwrap_or(u32::MAX);
        last
    }
}
