//! File and markup extraction, including Liquid, MyBatis and single-file components.

mod cobol;
pub mod extract_file;
pub mod extract_language_source;
pub mod extract_language_source_with;
pub mod extract_markup_file;
mod extract_markup_file_with;
mod kernel_message_error;
mod liquid;
mod mybatis;
mod rust_macro_calls;
mod sfc;
mod vbnet;
mod walker_fallback;
pub use extract_file::extract_file;
pub use extract_language_source::extract_language_source;
pub use extract_language_source_with::extract_language_source_with;
pub use extract_markup_file::extract_markup_file;
#[cfg(test)]
mod extract_file_tests;
#[cfg(test)]
mod extract_language_source_tests;
#[cfg(test)]
mod extract_language_source_with_tests;
#[cfg(test)]
mod extract_markup_file_tests;
#[cfg(test)]
mod extract_markup_file_with_tests;
#[cfg(test)]
mod kernel_message_error_tests;
#[cfg(test)]
mod walker_fallback_tests;
#[cfg(test)]
mod walker_fallback_ts_tests;
#[cfg(test)]
mod walker_fallback_js_tests;
#[cfg(test)]
mod walker_fallback_kotlin_tests;
#[cfg(test)]
mod walker_fallback_dart_tests;
#[cfg(test)]
mod walker_fallback_lua_tests;
#[cfg(test)]
mod walker_fallback_luau_tests;
#[cfg(test)]
mod walker_fallback_csharp_tests;
