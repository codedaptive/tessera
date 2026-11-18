//! Named functions inside a body become their own nodes (f2b04c92 tree-sitter.ts:7637-7706).

use super::super::{extract_name, ExtractorContext};
use super::{curried_wrapper_bound_name, declarator_bound_function, react_hook_bound_name};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// A function declaration or named function expression, or an anonymous one a binding names: a React handler hook
    /// (`const onPress = useCallback(() => {…})`), a curried wrapper (`const run = Effect.fn("x")(function* () {…})`),
    /// or a simple declarator (`const handleClear = () => {…}`, #1669). The function walks its own body, so true means
    /// the subtree is consumed. Any other anonymous function keeps its calls with the enclosing owner.
    pub(crate) fn extract_body_callable(&mut self, node: Node) -> bool {
        if !self.extractor.function_types().contains(&node.kind()) {
            return false;
        }
        let name = extract_name(node, self);
        if !name.is_empty() && name != "<anonymous>" {
            self.extract_callable(node, NodeKind::Function, None);
            return true;
        }
        let language = self.extractor.language();
        let bound = react_hook_bound_name(node, &self.walk_source(), language)
            .or_else(|| curried_wrapper_bound_name(node, &self.walk_source(), language));
        if let Some(binding) = bound {
            self.extract_callable(node, NodeKind::Function, Some(binding));
            return true;
        }
        if declarator_bound_function(node, &self.walk_source(), language) {
            self.extract_callable(node, NodeKind::Function, None);
            return true;
        }
        false
    }
}
