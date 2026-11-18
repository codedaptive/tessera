//! The names one Pascal parameter, `var` or `const` declaration declares (tree-sitter.ts:9394-9400).

use super::super::ExtractorContext;
use ::tree_sitter::Node;
use std::collections::HashMap;

impl ExtractorContext<'_> {
    /// Each `identifier` child of `decl`, lowercased, into `names` with the type the declaration gives it (its
    /// first `type` or `typeref` child, as `pascal_local_type_name` names it).
    pub(crate) fn declare_pascal_local(&self, names: &mut HashMap<String, Option<String>>, decl: Node) {
        let mut cursor = decl.walk();
        let declared = decl.named_children(&mut cursor).find(|c| matches!(c.kind(), "type" | "typeref"));
        let type_name = self.pascal_local_type_name(declared);
        for id in decl.named_children(&mut cursor).filter(|c| c.kind() == "identifier") {
            names.insert(self.walk_source().node_text(id).to_lowercase(), type_name.clone());
        }
    }
}
