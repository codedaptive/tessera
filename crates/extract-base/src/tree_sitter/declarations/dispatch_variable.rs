//! The variable-declaration rung of the declaration ladder (f2b04c92 tree-sitter.ts:1808-1848).

use crate::tree_sitter::DispatchOutcome;
use crate::tree_sitter::ExtractorContext;
use crate::tree_sitter::WalkedSyntaxIds;
use ::tree_sitter::Node;

/// C/C++ specifiers that define a type when they carry a body (c-cpp.ts:47, 193-195).
const CLASS_LIKE_SPECIFIERS: [&str; 4] =
    ["class_specifier", "struct_specifier", "union_specifier", "enum_specifier"];

impl ExtractorContext<'_> {
    /// Declines node kinds outside `variable_types` and, inside a class, all but constant assignments
    /// (such as Ruby `CONST = …`).
    pub(crate) fn dispatch_variable(&mut self, node: Node) -> Option<DispatchOutcome> {
        if !self.extractor.variable_types().contains(&node.kind()) {
            return None;
        }
        if self.inside_class() && !is_class_scope_constant_assignment(node) {
            return None;
        }
        // A type defined in the declaration (`struct Foo {…} foo;`) is a definition like one on its own, and
        // the variables keep their nodes beside it.
        let defined_type = node
            .child_by_field_name("type")
            .filter(|ty| self.walk_declared_types && is_class_like_definition(*ty));
        if let Some(defined_type) = defined_type {
            self.visit_node(defined_type);
        }
        let walked = self.extract_variable(node);
        // The visited type captured its own callbacks; otherwise skip what the variables walked. The pin uses
        // one set or the other, never their union.
        let walked = defined_type.map_or(walked, |ty| WalkedSyntaxIds::from([ty.id()]));
        Some(DispatchOutcome::StopAfterCapture { walked })
    }
}

/// A Ruby assignment whose left side is a `constant` (tree-sitter.ts:2284-2288).
fn is_class_scope_constant_assignment(node: Node) -> bool {
    node.kind() == "assignment"
        && node
            .child_by_field_name("left")
            .or_else(|| node.named_child(0))
            .is_some_and(|left| left.kind() == "constant")
}

fn is_class_like_definition(node: Node) -> bool {
    CLASS_LIKE_SPECIFIERS.contains(&node.kind()) && node.child_by_field_name("body").is_some()
}
