//! source-files's modules from the extract lane.

mod hash_content;
mod indexed_text;
mod is_valid_utf8;
pub mod utf16_prefix;
pub use hash_content::hash_content;
pub use indexed_text::indexed_text;
pub use is_valid_utf8::is_valid_utf8;
pub use utf16_prefix::utf16_prefix;
#[cfg(test)]
mod hash_content_tests;
#[cfg(test)]
mod indexed_text_tests;
#[cfg(test)]
mod is_valid_utf8_tests;
#[cfg(test)]
mod utf16_prefix_tests;
