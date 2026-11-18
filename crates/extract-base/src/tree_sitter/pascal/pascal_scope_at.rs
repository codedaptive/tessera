//! The class and routine a Pascal name belongs to (the fork's pascalScopeAt, tree-sitter.ts:9934-9963).

use super::super::ExtractorContext;
use super::PascalNameScope;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// The innermost scope's class and routine for a name at `at`'s line; `None` outside any code. Where the tree has
    /// errors, a routine whose header didn't parse is a block outside any routine, or part of the routine above it, so
    /// the source text says: the last text header at or before the line is the name's when it comes after the walked
    /// routine's header, unless the walked routine has a header and the text's is where the unit's code resumes.
    pub(crate) fn pascal_scope_at(&mut self, at: Node) -> Option<PascalNameScope> {
        let scope = self.pascal.scopes.last()?;
        let start_line = scope.start_line;
        let own = PascalNameScope { class_qn: scope.class_qn.clone(), routine: scope.routine.clone(), text: None };
        if !self.pascal_tree_broken(at) {
            return Some(own);
        }
        if self.pascal.text_routines.is_none() {
            let routines = self.read_pascal_text_routines();
            self.pascal.text_routines = Some(routines);
        }
        let routines = self.pascal.text_routines.as_deref().unwrap_or_default();
        let line = u32::try_from(self.layer.start_position(at).row + 1).unwrap_or(u32::MAX);
        let Some(hit) = routines.partition_point(|r| r.line <= line).checked_sub(1) else {
            return Some(own);
        };
        let text = &routines[hit];
        if text.line <= start_line || (start_line > 0 && text.routine.is_none()) {
            return Some(own);
        }
        Some(PascalNameScope { class_qn: text.class_qn.clone(), routine: text.routine.clone(), text: Some(hit) })
    }
}
