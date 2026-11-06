//! Test-only mappings for exercising the generic walker, never a production language registration.

use super::*;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::ReferenceKind;

pub struct Config {
    pub functions: &'static [&'static str],
    pub classes: &'static [&'static str],
    pub methods: &'static [&'static str],
    pub interfaces: &'static [&'static str],
    pub structs: &'static [&'static str],
    pub unions: &'static [&'static str],
    pub enums: &'static [&'static str],
    pub members: &'static [&'static str],
    pub aliases: &'static [&'static str],
    pub fields: &'static [&'static str],
    pub properties: &'static [&'static str],
    pub variables: &'static [&'static str],
    pub imports: &'static [&'static str],
    pub packages: &'static [&'static str],
    pub hooks: Box<dyn LanguageHooks>,
    pub metadata: Box<dyn MetadataHooks>,
    pub options: fn() -> WalkerOptions,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            functions: &["function_item"],
            classes: &[],
            methods: &[],
            interfaces: &[],
            structs: &[],
            unions: &[],
            enums: &[],
            members: &[],
            aliases: &[],
            fields: &[],
            properties: &[],
            variables: &[],
            imports: &[],
            packages: &[],
            hooks: Box::new(()),
            metadata: Box::new(()),
            options: WalkerOptions::default,
        }
    }
}
impl LanguageExtractor for Config {
    fn grammar(&self) -> ::tree_sitter::Language {
        tree_sitter_rust::LANGUAGE.into()
    }
    fn language(&self) -> Language {
        Language::Rust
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
    fn struct_types(&self) -> &'static [&'static str] {
        self.structs
    }
    fn union_types(&self) -> &'static [&'static str] {
        self.unions
    }
    fn enum_types(&self) -> &'static [&'static str] {
        self.enums
    }
    fn enum_member_types(&self) -> &'static [&'static str] {
        self.members
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        self.aliases
    }
    fn field_types(&self) -> &'static [&'static str] {
        self.fields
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
    fn package_types(&self) -> &'static [&'static str] {
        self.packages
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression"]
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self.hooks.as_ref()
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self.metadata.as_ref()
    }
    fn options(&self) -> WalkerOptions {
        (self.options)()
    }
}

pub fn run(source: &str, config: &Config) -> ExtractionResult {
    extract_tree_sitter("src/test.rs", source, config)
}
pub fn named<'a>(result: &'a ExtractionResult, name: &str) -> &'a ::shared::Node {
    result
        .nodes
        .iter()
        .find(|n| n.name == name)
        .unwrap_or_else(|| panic!("missing {name}: {:?}", result.nodes))
}
pub fn refs<'a>(result: &'a ExtractionResult, from: &str) -> Vec<&'a str> {
    result
        .unresolved_references
        .iter()
        .filter(|r| {
            r.from_node_id == from && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        })
        .map(|r| r.reference_name.as_str())
        .collect()
}
pub use super::test_context::with_context;
