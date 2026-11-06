//! Test-only Rust grammar mappings without hook overrides, exercising the common walker with default hooks.
//! This adapter is not routed in production.

use super::LanguageExtractor;
use crate::shared::Language;

pub struct RustTestExtractor;

impl LanguageExtractor for RustTestExtractor {
    fn grammar(&self) -> tree_sitter::Language {
        tree_sitter_rust::LANGUAGE.into()
    }

    fn language(&self) -> Language {
        Language::Rust
    }

    fn function_types(&self) -> &'static [&'static str] {
        &["function_item"]
    }

    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression"]
    }

    fn import_types(&self) -> &'static [&'static str] {
        &["use_declaration"]
    }

    fn name_field(&self) -> &'static str {
        "name"
    }

    fn body_field(&self) -> &'static str {
        "body"
    }

    fn params_field(&self) -> &'static str {
        "parameters"
    }
}
