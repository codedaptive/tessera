//! The tokens-saved estimate of an answer that replaces reading (server spec rules 24-28): the files it credits and
//! their baseline (`count_tokens_saved`), the line or JSON `saved` object it puts on a tool's result
//! (`with_tokens_saved`), and the read wrapper that notes an answer's used files for it (`noting_files`).

mod count_tokens_saved;
mod noting_files;
mod read_baseline_files;
mod saved_line;
mod saved_object;
mod tokens_saved;
mod with_tokens_saved;
pub use count_tokens_saved::count_tokens_saved;
pub use noting_files::noting_files;
pub use tokens_saved::TokensSaved;
pub use with_tokens_saved::with_tokens_saved;
#[cfg(test)]
mod count_tokens_saved_tests;
#[cfg(test)]
mod saved_line_tests;
#[cfg(test)]
mod saved_object_tests;
#[cfg(test)]
mod with_tokens_saved_tests;
