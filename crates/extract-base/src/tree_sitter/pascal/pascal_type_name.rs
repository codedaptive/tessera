//! The class or record name a Pascal declared type stands for (tree-sitter.ts:9449-9458).

use super::super::ExtractorContext;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// For a `type` or `typeref`: `TFoo` is `TFoo`, `Sys.TFoo` is `TFoo`, `TList<T>` is `TList`; anything a single
    /// identifier does not name (a pointer, an array, a routine type) is `None`.
    pub(crate) fn pascal_type_name(&self, declared: Option<Node>) -> Option<String> {
        let reference = match declared {
            Some(t) if t.kind() == "type" => t.named_child(0),
            other => other,
        }
        .filter(|r| r.kind() == "typeref")?;
        let named = reference.named_child(0)?;
        let id = match named.kind() {
            "typerefDot" => named.named_child(named.named_child_count().checked_sub(1)?),
            "typerefTpl" => named.named_child(0),
            _ => Some(named),
        }
        .filter(|id| id.kind() == "identifier")?;
        Some(self.walk_source().node_text(id).to_string())
    }
}
