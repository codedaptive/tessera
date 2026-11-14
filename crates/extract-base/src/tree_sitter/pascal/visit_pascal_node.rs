//! The Pascal-specific dispatch (tree-sitter.ts:8949-9096), asked before the declaration ladder.

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Handles a Pascal-specific node and says whether it did, so the generic dispatch skips its subtree.
    pub(crate) fn visit_pascal_node(&mut self, node: Node) -> bool {
        match node.kind() {
            "unit" | "program" | "library" => self.extract_pascal_module(node),
            // The name lives on `declType`; the inner node decides the kind.
            "declType" => self.extract_pascal_decl_type(node),
            "declUses" => self.extract_pascal_uses(node),
            "declConsts" => {
                let mut cursor = node.walk();
                for child in node.named_children(&mut cursor) {
                    if child.kind() == "declConst" {
                        self.extract_pascal_const(child);
                    }
                }
            }
            "declConst" => self.extract_pascal_const(node),
            // Containers: a `declSection`'s members read their visibility through the hooks.
            "declTypes" | "declSection" | "interface" | "implementation" => self.visit_named_children(node),
            "declVars" => self.extract_pascal_vars(node),
            // The declaration in the interface section has the node; the implementation adds its calls.
            "defProc" => self.extract_pascal_def_proc(node),
            "declProp" | "declField" => self.extract_pascal_member(node),
            "exprCall" => self.extract_pascal_call(node, false),
            "block" | "blockTr" | "initialization" | "finalization" => self.visit_pascal_outer_block(node),
            _ => return false,
        }
        true
    }
}
