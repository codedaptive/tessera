//! A name a Pascal routine's body declares where it stands (tree-sitter.ts:9408-9447).

use super::super::ExtractorContext;
use super::pascal_named_child;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// An inline `var`, a `for` or `for … in` loop's variable, or an `on E: EFoo do` handler's joins the innermost
    /// scope's locals before the code that uses it is walked. `var List := TStringList.Create;` with no written type
    /// takes the class it creates. A loop over a name already declared keeps the declared type.
    pub(crate) fn declare_pascal_inline(&mut self, node: Node) {
        if self.pascal.scopes.is_empty() {
            return;
        }
        let (id, type_name) = match node.kind() {
            "varAssignDef" | "varDef" => {
                let mut cursor = node.walk();
                let declared = node.named_children(&mut cursor).find(|c| matches!(c.kind(), "typeref" | "type"));
                let type_name = self.pascal_local_type_name(declared).or_else(|| self.pascal_created_class(node));
                (pascal_named_child(node, "identifier"), type_name)
            }
            "foreach" => (node.child_by_field_name("iterator"), None),
            "for" => (pascal_named_child(node, "assignment").and_then(|a| a.named_child(0)), None),
            "exceptionHandler" => (
                node.child_by_field_name("variable"),
                self.pascal_type_name(pascal_named_child(node, "typeref")),
            ),
            _ => return,
        };
        let Some(id) = id.filter(|id| id.kind() == "identifier") else {
            return;
        };
        let name = self.walk_source().node_text(id).to_lowercase();
        if let Some(scope) = self.pascal.scopes.last_mut() {
            if type_name.is_some() || !scope.locals.contains_key(&name) {
                scope.locals.insert(name, type_name);
            }
        }
    }

    /// The class `TFoo` in `var X := TFoo.Create;`: the value assigned to the declaration is an `exprDot` from a bare
    /// identifier to `Create` (any case).
    fn pascal_created_class(&self, declaration: Node) -> Option<String> {
        let assignment = declaration.parent().filter(|p| p.kind() == "assignment")?;
        let value = assignment.named_child(assignment.named_child_count().checked_sub(1)?)?;
        if value.kind() != "exprDot" {
            return None;
        }
        let class = value.named_child(0).filter(|c| c.kind() == "identifier")?;
        let ctor = value.named_child(value.named_child_count() - 1).filter(|c| c.kind() == "identifier")?;
        self.walk_source().node_text(ctor)
            .eq_ignore_ascii_case("create")
            .then(|| self.walk_source().node_text(class).to_string())
    }
}
