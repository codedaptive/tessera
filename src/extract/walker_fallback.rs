//! Supported kernel defers try the language's error-recovering walker before framework extraction.

use super::ccpp::{CExtractor, CppExtractor};
use super::cppmacro::append_cpp_macro_methods;
use super::preparse::pre_parse;
use super::swift::SwiftExtractor;
use super::tree_sitter::{extract_tree_sitter, LanguageExtractor};
use super::KernelError;
use crate::shared::{ExtractionResult, Language};

pub(crate) fn walker_fallback(
    file_path: &str,
    content: &str,
    language: Language,
    err: KernelError,
) -> Result<ExtractionResult, KernelError> {
    if !matches!(err, KernelError::Defer(_)) {
        return Err(err);
    }
    let Some(extractor) = walker_extractor(language) else {
        return Err(err);
    };
    let mut result = crate::stack::run_guarded(|| {
        Ok(extract_tree_sitter(file_path, content, extractor.as_ref()))
    })
    .map_err(|_| err)?;
    if language == Language::Cpp {
        append_cpp_macro_methods(
            &mut result,
            file_path,
            content,
            &pre_parse(file_path, content, Language::Cpp),
        );
    }
    Ok(result)
}

fn walker_extractor(language: Language) -> Option<Box<dyn LanguageExtractor>> {
    match language {
        Language::Swift => Some(Box::new(SwiftExtractor)),
        Language::Rust => Some(Box::new(super::rust::RustExtractor)),
        Language::C => Some(Box::new(CExtractor)),
        Language::Cpp => Some(Box::new(CppExtractor)),
        _ => None,
    }
}
