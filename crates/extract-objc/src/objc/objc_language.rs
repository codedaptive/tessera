//! Objective-C grammar mappings from the fork's `objcExtractor` (`languages/objc.ts` at 4fdda779). Only
//! `@interface` mints a class; `@implementation` reuses it through `visit_node`. A protocol is a `Protocol`.
//! Holds an `unsafe` block: `grammar()` calls the vendored C entry point `kernel_grammars::tree_sitter_objc` through
//! FFI (`LanguageFn::from_raw`), which Rust cannot check.

use super::ObjcExtractor;
use ::extract_base::tree_sitter::{LanguageExtractor, LanguageHooks, MetadataHooks, WalkerOptions};
use ::shared::{Language, NodeKind};

impl LanguageExtractor for ObjcExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        // SAFETY: `tree_sitter_objc` is the C entry point of the grammar kernel-grammars compiles and links; it takes
        // no arguments and returns the static `TSLanguage` its generated parser defines.
        unsafe { ::tree_sitter_language::LanguageFn::from_raw(::kernel_grammars::tree_sitter_objc) }.into()
    }
    fn language(&self) -> Language {
        Language::Objc
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["function_definition"]
    }
    fn class_types(&self) -> &'static [&'static str] {
        &["class_interface"]
    }
    fn method_types(&self) -> &'static [&'static str] {
        &["method_definition"]
    }
    fn interface_types(&self) -> &'static [&'static str] {
        &["protocol_declaration"]
    }
    fn struct_types(&self) -> &'static [&'static str] {
        &["struct_specifier"]
    }
    fn union_types(&self) -> &'static [&'static str] {
        &["union_specifier"]
    }
    fn enum_types(&self) -> &'static [&'static str] {
        &["enum_specifier"]
    }
    fn enum_member_types(&self) -> &'static [&'static str] {
        &["enumerator"]
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        &["type_definition"]
    }
    fn import_types(&self) -> &'static [&'static str] {
        &["preproc_include"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression", "message_expression"]
    }
    fn variable_types(&self) -> &'static [&'static str] {
        &["declaration"]
    }
    fn property_types(&self) -> &'static [&'static str] {
        &["property_declaration"]
    }
    fn name_field(&self) -> &'static str {
        "declarator"
    }
    /// The fork's `interfaceKind: 'protocol'`.
    fn options(&self) -> WalkerOptions {
        WalkerOptions { interface_kind: Some(NodeKind::Protocol), ..WalkerOptions::default() }
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}
