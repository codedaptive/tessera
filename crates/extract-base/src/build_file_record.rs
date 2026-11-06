//! `build_file_record`: the `FileRecord` the index stores for one extracted file.

use super::detect_generated_file;
use ::source_files::hash_content;
use ::source_files::SourceStat;
use ::shared::ExtractionResult;
use ::shared::FileRecord;
use ::shared::Language;

/// The fork's `buildFileRecord` (`src/extraction/index.ts`). `content` is the text that was extracted, from
/// `indexed_text` (so an oversize file's is its stamp); `stat` is from `read_bounded_source`; `indexed_at` is the
/// caller's clock in milliseconds since the epoch. The node count is the result's, before any store-time filtering;
/// errors are kept only when there are some; `generated` is decided here, once, from the path and the content.
pub fn build_file_record(
    file_path: &str,
    content: &str,
    language: Language,
    stat: &SourceStat,
    result: &ExtractionResult,
    indexed_at: i64,
) -> FileRecord {
    FileRecord {
        path: file_path.to_string(),
        content_hash: hash_content(content),
        language,
        size: stat.size,
        modified_at: stat.modified_at,
        indexed_at,
        node_count: result.nodes.len() as u32,
        errors: (!result.errors.is_empty()).then(|| result.errors.clone()),
        generated: Some(detect_generated_file(file_path, content)),
    }
}
