//! One `imports` reference per default, named or namespace binding in a TS/JS `import_clause`, so an
//! imported-but-unused-in-calls symbol still records its dependency (f2b04c92 tree-sitter.ts:4977-5009).
//! A side-effect import binds none.

use super::ExtractorContext;
use crate::shared::EdgeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub fn emit_import_binding_refs(&mut self, node: Node) {
        let mut cursor = node.walk();
        let Some(clause) = node
            .named_children(&mut cursor)
            .find(|c| c.kind() == "import_clause")
        else {
            return;
        };
        let mut cursor = clause.walk();
        for child in clause.named_children(&mut cursor) {
            match child.kind() {
                "identifier" => push_binding(self, Some(child)),
                "named_imports" => {
                    let mut specs = child.walk();
                    for spec in child.named_children(&mut specs) {
                        if spec.kind() == "import_specifier" {
                            push_binding(
                                self,
                                spec.child_by_field_name("alias")
                                    .or_else(|| spec.child_by_field_name("name"))
                                    .or_else(|| spec.named_child(0)),
                            );
                        }
                    }
                }
                "namespace_import" => {
                    let mut names = child.walk();
                    let identifier = child
                        .named_children(&mut names)
                        .find(|c| c.kind() == "identifier");
                    push_binding(self, identifier.or_else(|| child.named_child(0)));
                }
                _ => {}
            }
        }
    }
}

fn push_binding(ctx: &mut ExtractorContext, name: Option<Node>) {
    let Some(name) = name else {
        return;
    };
    let text = &ctx.source[name.byte_range()];
    if !text.is_empty() {
        ctx.add_ref(text.to_string(), EdgeKind::Imports, name);
    }
}
