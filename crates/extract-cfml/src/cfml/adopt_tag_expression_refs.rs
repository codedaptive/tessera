//! The reattribution half of the fork's `extractTagExpressions` (cfml-extractor.ts).

use super::{tag_expression_at, CfmlExtractor};
use ::shared::{ExtractionResult, Severity};

impl CfmlExtractor<'_> {
    /// Takes the references of `result`, the extraction of `tag_expression_source`'s text: each goes to the scope
    /// whose expression contains it, with the file's path and language, its column moved back to the file's when it
    /// is on the expression's first line (only that line moved). Nodes are dropped: an expression declares nothing
    /// (`<cfset var x = …>` is a function local), so a closure written in one is part of its scope's code. Only
    /// genuine errors are kept: a broken expression is routine in hand-written markup, and an expressions-only
    /// source always earns the walker's "no symbols" warning.
    pub(super) fn adopt_tag_expression_refs(&mut self, result: ExtractionResult) {
        for mut reference in result.unresolved_references {
            let row = reference.line.saturating_sub(1);
            let Some(expr) = tag_expression_at(&self.tag_expressions, row, reference.column) else {
                continue;
            };
            if row == expr.row {
                reference.column = (reference.column + expr.column).saturating_sub(expr.text_column);
            }
            reference.from_node_id.clone_from(&expr.scope_id);
            reference.file_path = Some(self.file_path.to_string());
            reference.language = Some(self.language);
            self.result.unresolved_references.push(reference);
        }
        let errors = result.errors.into_iter().filter(|e| e.severity == Severity::Error);
        self.result.errors.extend(errors);
    }
}
