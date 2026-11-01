//! Generated-file detection, the fork's `src/extraction/generated-detection.ts`: the filename convention, the header
//! banner, and unnamed minified scripts, joined into the `generated` flag a `FileRecord` carries.

mod block_delims;
mod comment_leader;
mod detect_generated_file;
mod generated_content_patterns;
mod generated_stem;
mod has_generated_header;
mod is_minified_content;

pub use detect_generated_file::detect_generated_file;
pub use has_generated_header::has_generated_header;
pub use is_minified_content::is_minified_content;
// Kept so tools' `use crate::extract::is_generated_file;` still builds until tools imports `crate::shared` directly.
pub use crate::shared::is_generated_file;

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
#[cfg(test)]
mod is_minified_content_tests;
