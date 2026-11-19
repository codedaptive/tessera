//! Distinctive file/type-scope values are targets.
//! Variables, constants, functions, methods and components retain reader extents.

use super::{super::ExtractorContext, value_refs_enabled, ValueRefScope};
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub fn capture_value_scope(&mut self, kind: NodeKind, name: &str, id: &str, syntax: Node) {
        if !value_refs_enabled(self.extractor.language(), self.value_refs) {
            return;
        }
        let variable = matches!(kind, NodeKind::Constant | NodeKind::Variable);
        let target_kind = variable
            && (self.extractor.language() != Language::Pascal || kind == NodeKind::Constant);
        if target_kind
            && name.encode_utf16().count() >= 3
            && name.bytes().any(|b| b.is_ascii_uppercase() || b == b'_')
            && self.node_stack.last().is_some_and(|parent| {
                ["file:", "class:", "module:", "struct:", "enum:"]
                    .iter()
                    .any(|prefix| parent.starts_with(prefix))
            })
        {
            let target = self
                .dependencies
                .targets
                .entry(name.into())
                .or_insert_with(|| (id.into(), 0));
            target.0 = id.into();
            target.1 += 1;
        }
        if variable
            || matches!(
                kind,
                NodeKind::Function | NodeKind::Method | NodeKind::Component
            )
        {
            // Capture the exact node passed to createNode (4fdda779 tree-sitter.ts:1348-1349).
            // Generic Rust variables pass an identifier, not its initializer's enclosing declaration (4412).
            self.dependencies.scopes.push(ValueRefScope {
                id: id.into(),
                name: name.into(),
                range: self.layer.byte_range(syntax),
                kind: syntax.kind(),
            });
        }
    }
}
