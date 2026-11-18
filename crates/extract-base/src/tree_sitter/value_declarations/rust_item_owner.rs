//! Associated Rust bindings use the impl's declared type even without a separately declared owner node.

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn rust_item_owner(&self, node: Node) -> Option<String> {
        let implementation = node
            .parent()
            .filter(|n| n.kind() == "declaration_list")?
            .parent()
            .filter(|n| n.kind() == "impl_item")?;
        let mut ty = implementation.child_by_field_name("type")?;
        while ty.kind() == "reference_type" {
            ty = ty.child_by_field_name("type")?;
        }
        super::super::execution::rust_impl_type_name(Some(ty), &self.walk_source())
            .or_else(|| Some(self.walk_source().node_text(ty).split_whitespace().collect::<Vec<_>>().join(" ")))
    }
}
