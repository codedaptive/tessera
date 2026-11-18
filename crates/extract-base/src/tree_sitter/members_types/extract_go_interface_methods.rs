//! Go interface methods are contained contracts with method-owned signature references.

use super::super::{ExtractorContext, NodeExtra, WalkSource};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_go_interface_methods(
        &mut self,
        interface: Node,
        owner: &str,
        declaration: Node,
    ) {
        let stack = self.node_stack.clone();
        self.push_scope(owner.to_string());
        for method in interface
            .named_children(&mut interface.walk())
            .filter(|n| matches!(n.kind(), "method_elem" | "method_spec"))
        {
            let Some(name) = method
                .child_by_field_name("name")
                .or_else(|| method.named_child(0))
            else {
                continue;
            };
            let name = self.walk_source().node_text(name);
            if name.is_empty() {
                continue;
            }
            // As-written text, sliced at parsed-text UTF-8 offsets: right where pre_parse keeps UTF-8 lengths.
            let source = WalkSource {
                text: if self.extractor.options().signature_as_written { self.source_as_written } else { self.source },
                layer: self.layer,
            };
            let Some(index) = self.create_node(
                NodeKind::Method,
                name,
                method,
                NodeExtra {
                    signature: self.extractor.metadata().signature(method, &source),
                    ..Default::default()
                },
            ) else {
                continue;
            };
            let id = self.result.nodes[index].id.clone();
            for field in ["parameters", "result"] {
                if let Some(ty) = method.child_by_field_name(field) {
                    self.extract_go_type_refs(ty, declaration, &id, false);
                }
            }
        }
        self.node_stack = stack;
    }
}
