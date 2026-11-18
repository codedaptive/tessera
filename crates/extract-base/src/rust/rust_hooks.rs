//! Rust receivers follow the enclosing impl; import names retain only the root module.

use super::RustExtractor;
use crate::tree_sitter::{rust_impl_type_name, ExtractorContext, ImportHookOutcome, ImportInfo, LanguageHooks};
use ::tree_sitter::Node;
use crate::tree_sitter::WalkSource;

impl LanguageHooks for RustExtractor {
    fn receiver_type(&self, node: Node, source: &WalkSource<'_>) -> Option<String> {
        let mut parent = node.parent();
        while let Some(ancestor) = parent {
            if ancestor.kind() == "impl_item" {
                return rust_impl_type_name(ancestor.child_by_field_name("type"), source);
            }
            parent = ancestor.parent();
        }
        None
    }
    fn extract_import(&self, node: Node, source: &WalkSource<'_>, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        let Some(argument) = node.named_children(&mut node.walk()).find(|child| {
            matches!(child.kind(), "scoped_use_list" | "scoped_identifier" | "use_list" | "identifier")
        }) else {
            return ImportHookOutcome::Declined;
        };
        ImportHookOutcome::Handled(ImportInfo {
            module_name: root_module(argument, source),
            signature: source[node.byte_range()].trim().to_string(),
            handled_refs: false,
        })
    }
}

fn root_module(mut node: Node, source: &str) -> String {
    loop {
        let Some(first) = node.named_child(0) else {
            return source[node.byte_range()].to_string();
        };
        if first.kind() != "scoped_identifier" {
            return source[first.byte_range()].to_string();
        }
        node = first;
    }
}
