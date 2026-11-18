//! The first configured file-level package wraps every declaration, even ones preceding it in the file.

use super::{ExtractorContext, NodeExtra};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub fn extract_file_package(&mut self, root: Node) {
        let mut cursor = root.walk();
        let Some(package) = root
            .named_children(&mut cursor)
            .find(|n| self.extractor.package_types().contains(&n.kind()))
        else {
            return;
        };
        let Some(name) = self.extractor.hooks().extract_package(package, &self.walk_source()) else {
            return;
        };
        if let Some(index) =
            self.create_node(NodeKind::Namespace, &name, package, NodeExtra::default())
        {
            self.push_scope(self.result.nodes[index].id.clone());
        }
    }
}
