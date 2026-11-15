//! Luau grammar mappings, fork 4fdda779 languages/luau.ts:15-21: Lua's (languages/lua.ts:62-85) plus
//! `type X = ...` and `export type X = ...` as type aliases.

use super::LuauExtractor;
use crate::tree_sitter::{LanguageExtractor, LanguageHooks, MetadataHooks};
use ::shared::Language;

impl LanguageExtractor for LuauExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        ::kernel::langs::grammar_for("luau").unwrap_or_else(|| panic!("luau grammar must be registered"))
    }
    fn language(&self) -> Language {
        Language::Luau
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["function_declaration"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["function_call"]
    }
    fn variable_types(&self) -> &'static [&'static str] {
        &["variable_declaration", "assignment_statement"]
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        &["type_definition"]
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}
