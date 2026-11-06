//! Each native declaration path returns exactly the roots executed under created binding owners.

use super::{ExtractorContext, WalkedSyntaxIds};
use crate::shared::Language;
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    pub(crate) fn extract_variable(&mut self, node: Node) -> WalkedSyntaxIds {
        match self.extractor.language() {
            Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx | Language::Cfscript | Language::Arkts => self.extract_js_variables(node),
            Language::Python | Language::Ruby => self.extract_assignment_variable(node),
            Language::Go => self.extract_go_variables(node),
            Language::Lua | Language::Luau => { self.extract_lua_variables(node); WalkedSyntaxIds::new() }
            Language::C | Language::Objc => { self.extract_c_variables(node); WalkedSyntaxIds::new() }
            Language::Swift => { self.extract_swift_variable(node); WalkedSyntaxIds::new() }
            _ => self.extract_generic_variable(node),
        }
    }
}
