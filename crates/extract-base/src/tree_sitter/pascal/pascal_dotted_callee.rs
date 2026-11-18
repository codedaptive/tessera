//! The name a Pascal paren'd call through an `exprDot` is recorded under (tree-sitter.ts:9476-9520).

use super::super::ExtractorContext;
use super::{is_delphi_type_name, is_js_word, pascal_named_child};
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// `TFoo.GetInstance().DoIt` for a call on a `TFoo`/`IFoo` factory's result (so resolution reads `DoIt`'s class
    /// from what the factory returns), `Obj.Method` for a receiver of identifiers alone, and empty for any other
    /// chain (`FPanel.Series().Clear(1)`, `TLog.Create.Write('x')`), which `push_pascal_chain_call` records link by
    /// link at `call`.
    pub(crate) fn pascal_dotted_callee(&mut self, dot: Node, call: Node) -> String {
        let source = self.walk_source();
        let mut cursor = dot.walk();
        let ids: Vec<Node> = dot.named_children(&mut cursor).filter(|c| c.kind() == "identifier").collect();
        let method = ids.last().map_or("", |id| source.node_text(*id));
        let inner = pascal_named_child(dot, "exprCall");
        if let Some(inner) = inner.filter(|_| !method.is_empty() && is_js_word(method)) {
            let inner_callee = match inner.named_child(0) {
                Some(first) if first.kind() == "exprDot" => self.pascal_identifier_names(first),
                Some(first) if first.kind() == "identifier" => source.node_text(first).to_string(),
                _ => String::new(),
            };
            if is_delphi_type_name(&inner_callee) {
                return format!("{inner_callee}().{method}");
            }
            self.push_pascal_chain_call(dot, "args", call);
            return String::new();
        }
        if dot.named_child(0).is_some_and(|receiver| receiver.kind() == "exprDot") {
            self.push_pascal_chain_call(dot, "args", call);
            return String::new();
        }
        self.pascal_identifier_names(dot)
    }

    /// The `identifier` children of `dot`, joined with `.`.
    fn pascal_identifier_names(&self, dot: Node) -> String {
        let mut cursor = dot.walk();
        let names: Vec<&str> = dot
            .named_children(&mut cursor)
            .filter(|c| c.kind() == "identifier")
            .map(|id| self.walk_source().node_text(id))
            .collect();
        names.join(".")
    }
}
