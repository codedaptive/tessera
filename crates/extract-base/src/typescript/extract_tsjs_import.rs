//! extractImport, fork 4fdda779 languages/typescript.ts:297-306 and javascript.ts:93-102.

use crate::is_js_whitespace;
use crate::tree_sitter::{ImportHookOutcome, ImportInfo};
use ::tree_sitter::Node;

/// An import statement's module is its `source` field with every quote removed, and its signature the
/// statement's text with JavaScript whitespace trimmed. Declined when there is no source or the module name is empty.
pub(crate) fn extract_tsjs_import(node: Node, source: &str) -> ImportHookOutcome {
    let Some(module) = node.child_by_field_name("source") else {
        return ImportHookOutcome::Declined;
    };
    let module_name: String = source[module.byte_range()].chars().filter(|c| !matches!(c, '\'' | '"')).collect();
    if module_name.is_empty() {
        return ImportHookOutcome::Declined;
    }
    ImportHookOutcome::Handled(ImportInfo {
        module_name,
        signature: source[node.byte_range()].trim_matches(is_js_whitespace).to_string(),
        handled_refs: false,
    })
}
