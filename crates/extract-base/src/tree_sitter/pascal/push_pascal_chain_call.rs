//! The outer method of a Pascal call through a chain of members and functions (the fork's pushPascalChainCall,
//! tree-sitter.ts:9664-9697).

use super::super::ExtractorContext;
use super::PASCAL_ROUTINE_TYPE;
use crate::markup::bare_ref;
use ::shared::EdgeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// `FPanel.Series.BeginUpdate;` (`mode` `call`, a statement) or `FPanel.Series().Clear(1)`,
    /// `TLog.Create.Write('x')` (`args`, written with its arguments): a references ref at `at` named
    /// `{mode@Class}.Head.Link.Method`, which resolution (the fork's resolution/pascal-scope) links to the method of what each
    /// link is declared to be or to nothing, never to a namesake of the last name. A head the routine declares is
    /// written as its declared type (`:TPanel`), and one declared with no class or a routine type records nothing. In
    /// a `with` body only a chain from `Self` or from a name declared with its type is recorded. Nothing for a chain
    /// with a link that is no name (`Items[0].Series.Clear`), nor for a routine header a broken tree parsed as one.
    pub(crate) fn push_pascal_chain_call(&mut self, callee: Node, mode: &str, at: Node) {
        if self.is_pascal_header_name(callee) {
            return;
        }
        let caller = self.node_stack.last().cloned();
        let scope = self.pascal_scope_at(at);
        let links = self.pascal_chain_links(callee);
        let (Some(caller), Some(scope), Some(mut links)) = (caller, scope, links) else {
            return;
        };
        let head = links[0].to_lowercase();
        let local = self.pascal_local_type(&head, scope.text);
        // The fork's `!local`: undeclared, declared with no type, or (as JavaScript reads it) an empty type.
        let untyped = local.as_ref().and_then(|declared| declared.as_deref()).is_none_or(str::is_empty);
        if self.pascal.with_depth > 0 && untyped && head != "self" {
            return;
        }
        if let Some(local) = local {
            match local {
                Some(declared) if declared != PASCAL_ROUTINE_TYPE => links[0] = format!(":{declared}"),
                _ => return,
            }
        }
        let class = scope.class_qn.as_deref().filter(|qn| !qn.is_empty()).map_or(String::new(), |qn| format!("@{qn}"));
        let (line, column) = self.position(self.layer.start_position(at).row, self.layer.start_byte(at));
        let reference_name = format!("{{{mode}{class}}}.{}", links.join("."));
        self.result.unresolved_references.push(bare_ref(&caller, reference_name, EdgeKind::References, line, column));
    }
}
