//! The vendored VB.NET grammar and the VB.NET language; every other setting is the trait's default.
//! Holds an `unsafe` block: `grammar()` calls the vendored C entry point `kernel_grammars::tree_sitter_vbnet`
//! through FFI (`LanguageFn::from_raw`), which Rust cannot check.

use super::VbnetExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::Language;

impl LanguageExtractor for VbnetExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        // SAFETY: `tree_sitter_vbnet` is the C entry point of the grammar kernel-grammars compiles and links; it
        // takes no arguments and returns the static `TSLanguage` its generated parser defines.
        unsafe { ::tree_sitter_language::LanguageFn::from_raw(::kernel_grammars::tree_sitter_vbnet) }.into()
    }
    fn language(&self) -> Language {
        Language::Vbnet
    }
}
