//! The vendored HCL grammar with no declaration type lists: every Terraform construct is a `block` or an
//! `attribute`, told apart by its first identifier, so `visit_node` drives the whole extraction.
//! Holds an `unsafe` block: `grammar()` calls the vendored C entry point `kernel_grammars::tree_sitter_terraform`
//! through FFI (`LanguageFn::from_raw`), which Rust cannot check.

use super::TerraformExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::extract_base::tree_sitter::LanguageHooks;
use ::shared::Language;

impl LanguageExtractor for TerraformExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        // SAFETY: `tree_sitter_terraform` is the C entry point of the grammar kernel-grammars compiles and links; it
        // takes no arguments and returns the static `TSLanguage` its generated parser defines.
        unsafe { ::tree_sitter_language::LanguageFn::from_raw(::kernel_grammars::tree_sitter_terraform) }.into()
    }
    fn language(&self) -> Language {
        Language::Terraform
    }
    fn name_field(&self) -> &'static str {
        ""
    }
    fn body_field(&self) -> &'static str {
        ""
    }
    fn params_field(&self) -> &'static str {
        ""
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
}
