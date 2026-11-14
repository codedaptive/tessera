//! The Pascal method index: the routines an implementation can belong to (tree-sitter.ts:9253-9278).

use super::super::ExtractorContext;
use ::shared::NodeKind;
use std::collections::HashMap;

impl ExtractorContext<'_> {
    /// The index, built from the nodes so far at its first use: each method's and function's lowercased name (the
    /// first node to take it keeps it), and each method's qualified name from every scope on, dotted and lowercased
    /// (`Unit::TFoo::Bar` gives `unit.tfoo.bar` and `tfoo.bar`; a later method with the same key takes it).
    pub(crate) fn pascal_method_index(&mut self) -> &mut HashMap<String, String> {
        let nodes = &self.result.nodes;
        self.pascal.method_index.get_or_insert_with(|| {
            let mut index = HashMap::new();
            for n in nodes.iter().filter(|n| matches!(n.kind, NodeKind::Method | NodeKind::Function)) {
                index.entry(n.name.to_lowercase()).or_insert_with(|| n.id.clone());
                let parts: Vec<&str> = n.qualified_name.split("::").collect();
                if n.kind == NodeKind::Method && parts.len() >= 2 {
                    for i in 0..parts.len() - 1 {
                        index.insert(parts[i..].join(".").to_lowercase(), n.id.clone());
                    }
                }
            }
            index
        })
    }
}
