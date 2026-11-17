//! The fork's `walkProgram` (cfml-extractor.ts).

use super::CfmlExtractor;
use ::tree_sitter::Node;

impl CfmlExtractor<'_> {
    /// Walks `root`'s children with one forward cursor, not an index loop: `extract_component` consumes a run of
    /// following siblings as the component body, so the walk resumes after what it consumed rather than visiting
    /// those cffunction and cfscript siblings again as top-level symbols. Outside a component is template scope: a
    /// cffunction there (rare, but legal in a `.cfm`) is a top-level function contained by the file, and template
    /// code's calls are the file's.
    pub(super) fn walk_program(&mut self, root: Node, file_id: &str) {
        let mut child = root.named_child(0);
        while let Some(node) = child {
            if node.kind() == "cf_component_open_tag" {
                child = self.extract_component(node, file_id).next_sibling();
                continue;
            }
            self.visit_tag(node, root.kind(), file_id, None, true);
            child = node.next_sibling();
        }
    }
}
