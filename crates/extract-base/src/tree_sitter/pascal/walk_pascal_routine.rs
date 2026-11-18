//! A Pascal routine's declarations and body, walked with the routine as their caller (tree-sitter.ts:9318-9350).

use super::super::ExtractorContext;
use super::PascalScope;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// The routine's `var` and `const` sections join its locals in order; a routine nested in it (between its header
    /// and its first `block`) is a function of its own qualified under `qualified_name`, seeing the names declared
    /// above it; the first `block` is the body (`{$IFDEF}`s around two bodies leave a second). Where the routine's
    /// tree has errors, its parse can swallow the unit's routines after it, which start their lines at or before
    /// its column: those, and any routine after the body, are walked as the unit's once this one is done.
    pub(crate) fn walk_pascal_routine(
        &mut self,
        node: Node,
        routine_id: String,
        class_qn: Option<String>,
        routine: String,
        qualified_name: &dyn Fn(&ExtractorContext) -> String,
    ) {
        let locals = self.pascal_routine_locals(node, true);
        let (start_line, column) = self.position(self.layer.start_position(node).row, self.layer.start_byte(node));
        self.pascal.scopes.push(PascalScope { locals, class_qn: class_qn.clone(), routine: Some(routine), start_line });
        self.push_scope(routine_id);
        let mut block = None;
        let mut misplaced = Vec::new();
        let broken = node.has_error();
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            match child.kind() {
                "declVars" | "declConsts" => self.declare_pascal_section(child),
                "defProc" => {
                    let outdented = broken && self.position(self.layer.start_position(child).row, self.layer.start_byte(child)).1 <= column;
                    if block.is_some() || outdented {
                        misplaced.push(child);
                    } else {
                        let outer = qualified_name(self);
                        self.extract_pascal_nested_routine(child, class_qn.clone(), &outer);
                    }
                }
                "block" if block.is_none() => block = Some(child),
                _ => {}
            }
        }
        if let Some(block) = block {
            self.visit_pascal_block(block, false);
        }
        self.pop_scope();
        self.pascal.scopes.pop();
        for child in misplaced {
            self.extract_pascal_def_proc(child);
        }
    }

    /// Each declaration of a `var` or `const` section declared in the innermost scope.
    fn declare_pascal_section(&mut self, section: Node) {
        let Some(mut locals) = self.pascal.scopes.last_mut().map(|scope| std::mem::take(&mut scope.locals)) else {
            return;
        };
        let mut cursor = section.walk();
        for decl in section.named_children(&mut cursor) {
            self.declare_pascal_local(&mut locals, decl);
        }
        if let Some(scope) = self.pascal.scopes.last_mut() {
            scope.locals = locals;
        }
    }
}
