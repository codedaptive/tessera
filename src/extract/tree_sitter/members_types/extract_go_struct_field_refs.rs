//! Embedded Go types are inheritance; declared field types and embedding arguments are references.

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_go_struct_field_refs(&mut self, declaration: Node, owner: &str) {
        let Some(fields) = declaration.child_by_field_name("type").and_then(|n| {
            n.named_children(&mut n.walk())
                .find(|n| n.kind() == "field_declaration_list")
        }) else {
            return;
        };
        for field in fields
            .named_children(&mut fields.walk())
            .filter(|n| n.kind() == "field_declaration")
        {
            let Some(mut ty) = field.child_by_field_name("type") else {
                continue;
            };
            if !field
                .named_children(&mut field.walk())
                .any(|n| n.kind() == "field_identifier")
            {
                let Some(args) = (ty.kind() == "generic_type")
                    .then(|| ty.child_by_field_name("type_arguments"))
                    .flatten()
                else {
                    continue;
                };
                ty = args;
            }
            self.extract_go_type_refs(ty, declaration, owner, true);
        }
    }
}
