//! Call references for the generic walker (f2b04c92 tree-sitter.ts extractCall 5308-6516). A language hook may handle
//! the call itself; either way the caller keeps walking the call's children, so nested calls get their own refs.

use super::execution::{
    function_call_name, is_word_name, method_invocation_name, normalize_call_name,
};
use super::ExtractorContext;
use ::shared::EdgeKind;
use ::shared::Language;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub fn extract_call(&mut self, node: Node) {
        if self.extractor.hooks().extract_call(node, self) {
            return;
        }
        let Some(caller) = self.node_stack.last().filter(|id| !id.is_empty()).cloned() else {
            return;
        };
        let language = self.extractor.language();
        // tree-sitter-ruby names a call's parts `receiver` and `method`, which the shapes below do not read.
        if language == Language::Ruby && matches!(node.kind(), "call" | "method_call") {
            self.extract_ruby_call(node);
            return;
        }
        let explicit = node
            .child_by_field_name("name")
            .zip(
                node.child_by_field_name("object")
                    .or_else(|| node.child_by_field_name("scope")),
            )
            .filter(|_| {
                matches!(
                    node.kind(),
                    "method_invocation" | "member_call_expression" | "scoped_call_expression"
                )
            });
        let (name, at) = match explicit {
            Some((name, object)) => (
                method_invocation_name(name, object, &self.walk_source(), language),
                node,
            ),
            None => function_call_name(node, &self.walk_source(), language),
        };
        let name = normalize_call_name(name, language);
        if name.is_empty() {
            return;
        }
        // A call through a C++ local bound from `&fn` (each branch assignment counts) calls every recorded target.
        if language == Language::Cpp && is_word_name(&name) {
            let targets = self
                .dependencies
                .cpp_fn_ptrs
                .get(&caller)
                .and_then(|locals| locals.get(&name))
                .filter(|targets| !targets.is_empty())
                .cloned();
            if let Some(targets) = targets {
                for target in targets {
                    self.add_ref(target, EdgeKind::Calls, node);
                }
                return;
            }
        }
        self.add_ref(name, EdgeKind::Calls, at);
    }
}
