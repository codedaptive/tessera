//! The fork's `extractInterfaceTag` (cfml-extractor.ts, #2091).

use super::CfmlExtractor;
use ::extract_base::markup::contains_edge;
use ::shared::{EdgeKind, NodeKind};
use ::tree_sitter::Node;

impl CfmlExtractor<'_> {
    /// `<cfinterface extends="IBase,IOther">…</cfinterface>`: a generic `cf_tag` (the grammar has no rule of its
    /// own for it), whose `<cffunction>` signatures are ordinary nested children. Named like a component, by its
    /// `name` attribute or else the file, so `<cfcomponent implements="ISearchable">` resolves to it; exported,
    /// contained by `container_id`, with one `extends` reference per comma-separated name. Its functions are its
    /// methods.
    pub(super) fn extract_interface_tag(&mut self, tag: Node, container_id: &str) {
        let start_tag = self.cf_start_tag(tag).unwrap_or(tag);
        let name = self.tag_attr(start_tag, "name").unwrap_or_else(|| self.component_name_from_path());
        let qualified_name = format!("{}::{name}", self.file_path);
        let mut interface = self.tag_node(NodeKind::Interface, &name, qualified_name, tag);
        interface.is_exported = Some(true);
        let id = interface.id.clone();
        self.result.nodes.push(interface);
        self.result.edges.push(contains_edge(container_id, &id));
        let extends = self.tag_attr(start_tag, "extends");
        self.push_inheritance_refs(&id, extends, EdgeKind::Extends, start_tag);
        self.delegate_nested_tags(tag, &id, Some(&name), true);
    }
}
