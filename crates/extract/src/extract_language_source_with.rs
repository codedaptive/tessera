//! Per-file language extraction, stopped by a cancel token, with a walker fallback for supported kernel deferrals.

use super::extract_file;
use super::extract_markup_file_with::extract_markup_file_with;
use super::rust_macro_calls::append_rust_macro_calls;
use super::walker_fallback::walker_fallback;
use ::extract_base::{ExtractCancel, KernelError, KERNEL_LANGUAGES};
use ::shared::{ExtractionResult, Language};

/// Extract the language part of the fork's `extractFromSource`: kernel languages use `extract_file`,
/// and other languages use `extract_markup_file_with`. A kernel `Defer` tries the language's error-recovering
/// walker when available, as in `src/extraction/tree-sitter.ts:10238-10251` at 4fdda779; other errors,
/// and deferrals without a walker, are returned unchanged.
/// For Rust, a Tessera pass of its own then appends the calls written in macro bodies, which the kernel and the walker
/// both leave unread, to either path's result (`append_rust_macro_calls`).
///
/// Cancel: a set `cancel` gives `Err(KernelError::Cancelled)`. It is checked before anything runs, after the kernel
/// returns (whatever it returned, so no walker fallback runs after a cancel), and inside the grammar walker
/// (`extract_tree_sitter_with`) for the fallback, ArkTS, COBOL, Erlang, Nix, Objective-C, Pascal source, Solidity, Terraform,
/// VB.NET and CFQuery.
/// The kernel's own parse is not stoppable, so a kernel-language file stops at the next of these points.
/// The Rust macro-call pass after the kernel or walker is not a cancel point: it is bounded, and checks no cancel.
///
/// This entry does not append framework contributions. Sync's `extract_from_source` owns that step;
/// `extract_one` reaches it through that function, which calls this entry with the run's token.
pub fn extract_language_source_with(
    file_path: &str,
    content: &str,
    language: Language,
    cancel: &ExtractCancel,
) -> Result<ExtractionResult, KernelError> {
    if cancel.is_set() {
        return Err(KernelError::Cancelled);
    }
    if !KERNEL_LANGUAGES.contains(&language) {
        return extract_markup_file_with(file_path, content, language, cancel);
    }
    let kernel = extract_file(file_path, content, language);
    if cancel.is_set() {
        return Err(KernelError::Cancelled);
    }
    let mut result =
        kernel.or_else(|err| walker_fallback(file_path, content, language, err, cancel))?;
    if language == Language::Rust {
        append_rust_macro_calls(&mut result, content);
    }
    Ok(result)
}
