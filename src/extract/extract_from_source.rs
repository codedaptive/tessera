//! Per-file language extraction followed by framework contributions.

use std::sync::Arc;

use super::framework_reference::framework_reference;
use super::walker_fallback::walker_fallback;
use super::{extract_file, extract_markup_file, KernelError, KERNEL_LANGUAGES};
use crate::resolve::frameworks::{extract_frameworks, FrameworkResolver};
use crate::shared::{ExtractionResult, Language};

/// Extract a file, then append its applicable frameworks' nodes and references, as the fork's
/// `src/extraction/tree-sitter.ts` `extractFromSource` does (9725-9836; framework block 9811-9834).
///
/// Order precondition: `frameworks` is the project's `FrameworkRegistry::detect` result narrowed to this
/// file with its order kept, giving the fork's registry order. This entry preserves the supplied order.
///
/// A kernel `Defer` takes the language's error-recovering walker when available; frameworks run only on success.
/// There is also no catch-to-warning step because resolve's `extract_frameworks` is infallible.
/// Edges, errors and duration stay as the language entry produced them; frameworks receive the original text.
///
/// The intended caller is sync's `extract_one`/reextract path. Sync owns detection, gating, persistence and stamping.
pub fn extract_from_source(
    file_path: &str,
    content: &str,
    language: Language,
    frameworks: &[Arc<dyn FrameworkResolver>],
) -> Result<ExtractionResult, KernelError> {
    let mut result = if KERNEL_LANGUAGES.contains(&language) {
        extract_file(file_path, content, language).or_else(|err| walker_fallback(file_path, content, language, err))
    } else {
        extract_markup_file(file_path, content, language)
    }?;
    append_frameworks(&mut result, file_path, content, language, frameworks);
    Ok(result)
}

/// Append the frameworks' nodes, then their converted references, touching no other field: the fork's
/// `durationMs` comes from the language extractor and its framework block (tree-sitter.ts 9811-9834) leaves it alone.
pub(super) fn append_frameworks(
    result: &mut ExtractionResult,
    file_path: &str,
    content: &str,
    language: Language,
    frameworks: &[Arc<dyn FrameworkResolver>],
) {
    let added = extract_frameworks(file_path, content, language, frameworks);
    result.nodes.extend(added.nodes);
    result.unresolved_references.extend(added.references.into_iter().map(framework_reference));
}
