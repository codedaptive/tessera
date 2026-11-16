//! CFScript's walker hooks: interface classification, imports and includes, the calls it names its own way, and
//! component supertypes.

use super::{cfscript_call, cfscript_import, component_inheritance, CfscriptExtractor};
use ::extract_base::tree_sitter::{ExtractorContext, ImportHookOutcome, LanguageHooks};
use ::shared::NodeKind;
use ::tree_sitter::Node;

impl LanguageHooks for CfscriptExtractor {
    /// `component` is reused for both `component { … }` and `interface { … }`: only the first token, an unnamed
    /// `component` or `interface`, differs.
    fn classify_class(&self, node: Node) -> NodeKind {
        match node.child(0).map(|c| c.kind()) {
            Some("interface") => NodeKind::Interface,
            _ => NodeKind::Class,
        }
    }
    fn extract_import(&self, node: Node, statement_source: &str, _ctx: &mut ExtractorContext) -> ImportHookOutcome {
        cfscript_import(node, statement_source).map_or(ImportHookOutcome::Declined, ImportHookOutcome::Handled)
    }
    fn extract_call(&self, node: Node, ctx: &mut ExtractorContext) -> bool {
        cfscript_call(node, ctx)
    }
    /// The walker runs this on class-like nodes with the component's scope open, so supertype references come from
    /// the component.
    fn synthesize_members(&self, node: Node, ctx: &mut ExtractorContext) {
        component_inheritance(node, ctx);
    }
}
