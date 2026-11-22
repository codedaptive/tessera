//! Test-only native extractor configs shared by the crate's tree_sitter tests. Each one binds its own grammar through
//! `::kernel::langs::grammar_for`; the node-type lists name what the walker treats as each kind for that test only.

use crate::tree_sitter::LanguageExtractor;
use crate::tree_sitter::LanguageHooks;
use crate::tree_sitter::MetadataHooks;
use crate::tree_sitter::WalkerOptions;
use ::shared::Language;
use ::shared::Visibility;
use crate::tree_sitter::WalkSource;

/// Test-only export metadata: a declaration under an `export_statement` is exported, as the pinned `isExported`
/// walks the parent chain. `Native` defaults its metadata to `()`, which supplies no export flag, so only tests
/// that intend the exported path configure this.
pub struct ExportAncestor;

impl MetadataHooks for ExportAncestor {
    fn is_exported(&self, node: ::tree_sitter::Node, _source: &WalkSource<'_>) -> Option<bool> {
        Some(std::iter::successors(node.parent(), |p| p.parent()).any(|p| p.kind() == "export_statement"))
    }
}

/// Test-only Rust visibility: a `visibility_modifier` child is public and anything else is private, as the pinned
/// `getVisibility` defaults Rust items to private.
pub struct RustVisibility;

impl MetadataHooks for RustVisibility {
    fn visibility(&self, node: ::tree_sitter::Node) -> Option<Visibility> {
        let public = (0..node.child_count()).filter_map(|i| node.child(i)).any(|c| c.kind() == "visibility_modifier");
        Some(if public { Visibility::Public } else { Visibility::Private })
    }
}

pub struct Native {
    pub grammar_id: &'static str,
    pub language: Language,
    pub functions: &'static [&'static str],
    pub classes: &'static [&'static str],
    pub methods: &'static [&'static str],
    pub structs: &'static [&'static str],
    pub enums: &'static [&'static str],
    pub members: &'static [&'static str],
    pub interfaces: &'static [&'static str],
    pub aliases: &'static [&'static str],
    pub fields: &'static [&'static str],
    pub properties: &'static [&'static str],
    pub variables: &'static [&'static str],
    pub calls: &'static [&'static str],
    pub unions: &'static [&'static str],
    pub imports: &'static [&'static str],
    pub instantiations: &'static [&'static str],
    pub packages: &'static [&'static str],
    pub params: &'static str,
    pub returns: &'static str,
    pub name: &'static str,
    pub body: &'static str,
    pub walker_options: fn() -> WalkerOptions,
    pub hooks: Box<dyn LanguageHooks>,
    pub metadata: Box<dyn MetadataHooks>,
}

impl Native {
    /// Every mapping the trait defaults, so a configuration names only what its case needs. The grammar id must
    /// be the language's own name, so a fixture cannot parse one language with another's grammar.
    pub fn new(grammar_id: &'static str, language: Language) -> Self {
        assert_eq!(grammar_id, language.as_str(), "grammar id must name its language");
        Self {
            grammar_id,
            language,
            functions: &[],
            classes: &[],
            methods: &[],
            structs: &[],
            enums: &[],
            members: &[],
            interfaces: &[],
            aliases: &[],
            fields: &[],
            properties: &[],
            variables: &[],
            calls: &["call_expression"],
            unions: &[],
            imports: &[],
            instantiations: &[],
            packages: &[],
            params: "parameters",
            returns: "return_type",
            name: "name",
            body: "body",
            walker_options: WalkerOptions::default,
            hooks: Box::new(()),
            metadata: Box::new(()),
        }
    }

    /// Like `new`, but fails at construction when the grammar id is not bound, so a typo cannot reach the parser.
    pub fn bound(grammar_id: &'static str, language: Language) -> Self {
        assert!(grammar_of(grammar_id, language).is_some(), "grammar id `{grammar_id}` is not bound");
        Self::new(grammar_id, language)
    }
}

/// The grammar a fixture parses with: the approved Erlang grammar for Erlang, otherwise the crate's binding.
fn grammar_of(grammar_id: &'static str, language: Language) -> Option<::tree_sitter::Language> {
    if matches!(language, Language::Erlang) {
        return Some(tree_sitter_erlang::LANGUAGE.into());
    }
    ::kernel::langs::grammar_for(grammar_id)
}

impl LanguageExtractor for Native {
    fn grammar(&self) -> ::tree_sitter::Language {
        grammar_of(self.grammar_id, self.language).expect("the fixture language has a bound grammar")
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
    fn struct_types(&self) -> &'static [&'static str] {
        self.structs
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
    fn call_types(&self) -> &'static [&'static str] {
        self.calls
    }
    fn union_types(&self) -> &'static [&'static str] {
        self.unions
    }
    fn import_types(&self) -> &'static [&'static str] {
        self.imports
    }
    fn instantiation_types(&self) -> &'static [&'static str] {
        self.instantiations
    }
    fn package_types(&self) -> &'static [&'static str] {
        self.packages
    }
    fn name_field(&self) -> &'static str {
        self.name
    }
    fn body_field(&self) -> &'static str {
        self.body
    }
    fn options(&self) -> WalkerOptions {
        (self.walker_options)()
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
    fn metadata(&self) -> &dyn MetadataHooks {
        self.metadata.as_ref()
    }
}
