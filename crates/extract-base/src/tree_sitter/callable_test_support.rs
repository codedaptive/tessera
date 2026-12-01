//! Test-only TypeScript syntax for exercising common callable behavior and its language gates.

use super::{LanguageExtractor, LanguageHooks, WalkerOptions};
use ::shared::Language;

pub struct CallableFixture {
    pub language: Language,
    pub params: &'static str,
    pub returns: &'static str,
    pub functions: &'static [&'static str],
    pub classes: &'static [&'static str],
    pub methods: &'static [&'static str],
    pub interfaces: &'static [&'static str],
    pub aliases: &'static [&'static str],
    pub properties: &'static [&'static str],
    pub variables: &'static [&'static str],
    pub imports: &'static [&'static str],
    pub instantiations: &'static [&'static str],
    pub hooks: Box<dyn LanguageHooks>,
    pub options: fn() -> WalkerOptions,
}
impl Default for CallableFixture {
    fn default() -> Self {
        Self {
            language: Language::Typescript,
            params: "parameters",
            returns: "return_type",
            functions: &[
                "function_declaration",
                "function_signature",
                "arrow_function",
                "function_expression",
            ],
            classes: &[],
            methods: &[],
            interfaces: &[],
            aliases: &[],
            properties: &[],
            variables: &[],
            imports: &[],
            instantiations: &[],
            hooks: Box::new(()),
            options: WalkerOptions::default,
        }
    }
}
impl LanguageExtractor for CallableFixture {
    fn grammar(&self) -> ::tree_sitter::Language {
        ::kernel::langs::grammar_for("typescript").expect("typescript grammar")
    }
    fn language(&self) -> Language {
        self.language
    }
    fn function_types(&self) -> &'static [&'static str] {
        self.functions
    }
    fn class_types(&self) -> &'static [&'static str] {
        self.classes
    }
    fn method_types(&self) -> &'static [&'static str] {
        self.methods
    }
    fn interface_types(&self) -> &'static [&'static str] {
        self.interfaces
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        self.aliases
    }
    fn property_types(&self) -> &'static [&'static str] {
        self.properties
    }
    fn variable_types(&self) -> &'static [&'static str] {
        self.variables
    }
    fn import_types(&self) -> &'static [&'static str] {
        self.imports
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression"]
    }
    fn instantiation_types(&self) -> &'static [&'static str] {
        self.instantiations
    }
    fn params_field(&self) -> &'static str {
        self.params
    }
    fn return_field(&self) -> &'static str {
        self.returns
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self.hooks.as_ref()
    }
    fn options(&self) -> WalkerOptions {
        (self.options)()
    }
}
