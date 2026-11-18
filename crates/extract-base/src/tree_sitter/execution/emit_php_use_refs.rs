//! The `imports` ref of a single PHP `use Foo\Bar\Baz;` (f2b04c92 tree-sitter.ts:5107-5120).

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Reads the statement's direct `namespace_use_clause` only: a grouped `use Foo\{A, B}` keeps its clauses under a
    /// group and links each where its import node is made.
    pub(crate) fn emit_php_use_refs(&mut self, node: Node) {
        let mut cursor = node.walk();
        let Some(clause) = node
            .named_children(&mut cursor)
            .find(|c| c.kind() == "namespace_use_clause")
        else {
            return;
        };
        let mut inner = clause.walk();
        let children: Vec<Node> = clause.named_children(&mut inner).collect();
        let name = children
            .iter()
            .find(|c| c.kind() == "qualified_name")
            .or_else(|| children.iter().find(|c| c.kind() == "name"));
        if let Some(name) = name {
            let fqn = self.walk_source().node_text(*name).to_string();
            self.push_php_use_ref(&fqn, node);
        }
    }
}
