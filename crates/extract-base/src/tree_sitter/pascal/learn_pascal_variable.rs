//! The names a Pascal body assigns to, learned as variables (the fork's learnPascalVariable, tree-sitter.ts:9875-9901).

use super::super::ExtractorContext;
use super::pascal_named_child;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// A bare name the code assigns to (`Run := 0`) or passes first to `Inc`/`Dec` (any case) is a variable, a field
    /// or a property wherever the same class's code reads it: it joins `assigned` under the routine's class (`""`:
    /// none). Not learned: a name the routine declares, the function's own name (its result, in the old style), and
    /// any name in a `with` body, which the `with` object may hold.
    pub(crate) fn learn_pascal_variable(&mut self, node: Node) {
        if self.pascal.with_depth > 0 {
            return;
        }
        let target = match node.kind() {
            "assignment" => node.named_child(0),
            "exprCall" => node
                .named_child(0)
                .filter(|callee| callee.kind() == "identifier" && is_inc_or_dec(self.walk_source().node_text(*callee)))
                .and_then(|_| pascal_named_child(node, "exprArgs"))
                .and_then(|args| args.named_child(0)),
            _ => None,
        };
        let Some(target) = target.filter(|target| target.kind() == "identifier") else {
            return;
        };
        let Some(scope) = self.pascal_scope_at(target) else {
            return;
        };
        let name = self.walk_source().node_text(target).to_lowercase();
        if scope.routine.as_deref() == Some(name.as_str()) || self.pascal_local_type(&name, scope.text).is_some() {
            return;
        }
        self.pascal.assigned.entry(scope.class_qn.unwrap_or_default()).or_default().insert(name);
    }
}

/// `/^(?:inc|dec)$/i`.
fn is_inc_or_dec(name: &str) -> bool {
    name.eq_ignore_ascii_case("inc") || name.eq_ignore_ascii_case("dec")
}
