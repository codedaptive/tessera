//! Generated-file detection, the fork's `src/extraction/generated-detection.ts`: the filename convention, the header
//! banner, and unnamed minified scripts, joined into the `generated` flag a `FileRecord` carries.

mod block_delims;
mod comment_leader;
mod detect_generated_file;
mod generated_content_patterns;
mod generated_stem;
mod has_generated_header;

pub use detect_generated_file::detect_generated_file;
pub use has_generated_header::has_generated_header;
// Kept so tools' `use crate::extract::is_generated_file;` still builds until tools imports `crate::shared` directly.
pub use crate::shared::is_generated_file;
// Kept so resolve's `use crate::extract::is_minified_content;` (src/resolve/name_match/visibility/is_minified_script.rs)
// still builds; removed once resolve imports `crate::shared` directly.
pub use crate::shared::is_minified_content;

#[cfg(test)]
mod block_delims_tests;
#[cfg(test)]
mod comment_leader_tests;
#[cfg(test)]
mod detect_generated_file_tests;
#[cfg(test)]
mod generated_content_patterns_tests;
#[cfg(test)]
mod generated_stem_tests;
#[cfg(test)]
mod has_generated_header_tests;
