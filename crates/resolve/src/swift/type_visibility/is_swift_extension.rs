//! `SwiftTypes::is_extension`: is a node an `extension` rather than a type's declaration?

use super::declares_extension::declares_extension;
use super::swift_types::SwiftTypes;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

impl SwiftTypes<'_> {
    /// Whether this Swift node is an `extension` of a type rather than its declaration. Extraction classifies an
    /// extension as a class (it is neither struct nor enum), so only class nodes are asked; the answer is read from
    /// the source and remembered.
    pub(crate) fn is_extension(&self, node: &Node) -> bool {
        if node.language != Language::Swift || node.kind != NodeKind::Class {
            return false;
        }
        if let Some(hit) = self.memo.extension.get(&node.id) {
            return hit;
        }
        let extension = self
            .lines_of(&node.file_path)
            .is_some_and(|lines| declares_extension(&lines, node));
        self.memo.extension.put(node.id.clone(), extension)
    }
}
