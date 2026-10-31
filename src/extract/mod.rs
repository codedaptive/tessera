//! Extract: the entry point to the parsing kernel mounted in `lib.rs` (upstream's `extract_file` and
//! `cfnptr_scan_files`, which its Node layer exposes, in Rust form), and the list of languages the kernel handles.
//! Owned by the extract lane.

mod cfnptr_sweep;
mod decode;
mod extract_file;
mod kernel_error;
mod kernel_languages;
mod ts_side_languages;

pub use cfnptr_sweep::*;
pub use extract_file::extract_file;
pub use kernel_error::KernelError;
pub use kernel_languages::KERNEL_LANGUAGES;
pub use ts_side_languages::TS_SIDE_LANGUAGES;

#[cfg(test)]
mod extract_file_tests;
#[cfg(test)]
mod kernel_error_tests;
#[cfg(test)]
mod kernel_languages_tests;
#[cfg(test)]
mod ts_side_languages_tests;
