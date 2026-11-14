//! Whether the Pascal file's tree has errors (the fork's `this.tree?.rootNode.hasError`, tree-sitter.ts:9916, 9944).

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// The root's `has_error`, reached from `node` up its parents at the first ask and kept for the file.
    pub(crate) fn pascal_tree_broken(&mut self, node: Node) -> bool {
        *self.pascal.tree_broken.get_or_insert_with(|| {
            let mut root = node;
            while let Some(parent) = root.parent() {
                root = parent;
            }
            root.has_error()
        })
    }
}
