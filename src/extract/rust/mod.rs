//! Rust's walker mappings and hooks, from languages/rust.ts at 4fdda779.

mod extract_rust_return_type;
mod rust_extractor;
mod rust_hooks;
mod rust_language;
mod rust_metadata;

pub(crate) use rust_extractor::RustExtractor;

#[cfg(test)]
mod rust_extractor_tests;
#[cfg(test)]
mod extract_rust_return_type_tests;
#[cfg(test)]
mod rust_hooks_tests;
#[cfg(test)]
mod rust_language_tests;
#[cfg(test)]
mod rust_metadata_tests;
