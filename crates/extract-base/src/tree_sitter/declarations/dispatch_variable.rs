//! The variable-declaration rung of the declaration ladder (f2b04c92 tree-sitter.ts:1808-1848; the Objective-C
//! `@implementation` case 4fdda779 tree-sitter.ts:1852-1861).

use crate::tree_sitter::{C_CLASS_LIKE_SPECIFIERS, DispatchOutcome, ExtractorContext, WalkedSyntaxIds};
use ::shared::Language;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Declines node kinds outside `variable_types` and, inside a class, all but constant assignments
    /// (such as Ruby `CONST = …`) and Objective-C declarations written in an `@implementation`
    /// (`static NSString *const kKey = @"…";`), which are file-scope C though they sit before `@end`.
    pub(crate) fn dispatch_variable(&mut self, node: Node) -> Option<DispatchOutcome> {
        if !self.extractor.variable_types().contains(&node.kind()) {
            return None;
        }
        if self.inside_class()
            && !is_class_scope_constant_assignment(node)
            && !is_objc_implementation_declaration(node, self.extractor.language())
        {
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

/// An Objective-C declaration whose parent is an `@implementation`'s `implementation_definition`.
fn is_objc_implementation_declaration(node: Node, language: Language) -> bool {
    language == Language::Objc && node.parent().is_some_and(|parent| parent.kind() == "implementation_definition")
}

fn is_class_like_definition(node: Node) -> bool {
    C_CLASS_LIKE_SPECIFIERS.contains(&node.kind()) && node.child_by_field_name("body").is_some()
}
