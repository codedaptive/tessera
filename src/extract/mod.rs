//! Extract: the entry point to the parsing kernel mounted in `lib.rs` (upstream's `extract_file` and
//! `cfnptr_scan_files`, which its Node layer exposes, in Rust form), the list of languages the kernel handles, the
//! entry for the languages extracted without it (`extract_markup_file`: the Svelte, Vue, Astro and Razor
//! components, Liquid, XML, native grammar-driven Erlang, and the file-level yaml, twig and properties), the per-file
//! entry `extract_from_source` that adds framework contributions after either low-level entry, and finding and
//! describing the files to index:
//! project configuration, discovery, language detection, content hashing, limits, generated detection and the
//! `FileRecord` built from an extraction. Public config loaders share a per-root mtime cache; `load_scan_config`
//! supplies discovery's four settings, while `add_include_ignored_patterns` provides an explicit opt-in writer.
//! Owned by the extract lane.

mod build_file_record;
mod ccpp;
mod cfnptr_sweep;
mod commonjs;
mod content;
mod cppmacro;
mod decode;
mod discover;
mod erlang;
mod extract_file;
mod extract_from_source;
mod extract_markup_file;
mod extraction_version;
mod file_level_languages;
mod framework_reference;
mod generated;
mod is_js_whitespace;
mod js;
mod kernel_error;
mod kernel_languages;
mod language;
mod limits;
mod liquid;
mod markup;
mod mybatis;
mod preparse;
mod project_config;
mod rust;
mod sfc;
mod ts_side_languages;
mod tree_sitter;
mod swift;
mod walker_fallback;

pub use build_file_record::build_file_record;
pub use cfnptr_sweep::*;
pub use content::*;
pub use discover::*;
pub use extract_file::extract_file;
pub use extract_from_source::extract_from_source;
pub use extract_markup_file::extract_markup_file;
pub use extraction_version::EXTRACTION_VERSION;
pub use file_level_languages::FILE_LEVEL_LANGUAGES;
pub use generated::*;
pub(crate) use is_js_whitespace::is_js_whitespace;
pub use kernel_error::KernelError;
pub use kernel_languages::KERNEL_LANGUAGES;
pub use language::*;
pub use limits::*;
pub use project_config::*;
pub use ts_side_languages::TS_SIDE_LANGUAGES;

#[cfg(test)]
mod build_file_record_tests;
#[cfg(test)]
mod extract_file_tests;
#[cfg(test)]
mod extract_from_source_tests;
#[cfg(test)]
mod extract_markup_file_tests;
#[cfg(test)]
mod extraction_version_tests;
#[cfg(test)]
mod file_level_languages_tests;
#[cfg(test)]
mod framework_reference_tests;
#[cfg(test)]
mod is_js_whitespace_tests;
#[cfg(test)]
mod kernel_error_tests;
#[cfg(test)]
mod kernel_languages_tests;
#[cfg(test)]
mod ts_side_languages_tests;
#[cfg(test)]
mod walker_fallback_tests;
