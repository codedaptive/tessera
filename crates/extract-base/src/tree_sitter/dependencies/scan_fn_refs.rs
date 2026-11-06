//! Capture-only fallback for a consumed subtree; executed roots and nested callables keep their owners
//! (f2b04c92 tree-sitter.ts:1136-1163).

use super::super::{ExtractorContext, WalkedSyntaxIds};
use super::function_ref_spec;
use crate::shared::Language;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// Captures function-as-value candidates without extracting nodes, imports or calls or changing scope. Skips
    /// the exact roots in `walked`, stops past depth 12, and stops at nested callables to leave their bodies to
    /// their own walks. The depth bound limits work in the capture-only fallback.
    pub(crate) fn scan_fn_refs_skipping(
        &mut self,
        node: Node,
        depth: usize,
        walked: Option<&WalkedSyntaxIds>,
    ) {
        if function_ref_spec(self.extractor.language()).is_none()
            || depth > 12
            || walked.is_some_and(|ids| ids.contains(&node.id()))
        {
            return;
        }
        let lua_function = matches!(self.extractor.language(), Language::Lua | Language::Luau)
            && node.kind() == "function_definition";
        let callable = self.extractor.function_types().contains(&node.kind())
            || lua_function
            || matches!(
                node.kind(),
                "arrow_function" | "function_expression" | "lambda_literal" | "lambda_expression"
            );
        if depth > 0 && callable {
            return;
        }
        self.capture_fn_refs(node);
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            self.scan_fn_refs_skipping(child, depth + 1, walked);
        }
    }

    /// The scan with no executed roots to skip.
    pub fn scan_fn_refs(&mut self, node: Node, depth: usize) {
        self.scan_fn_refs_skipping(node, depth, None);
    }
}
