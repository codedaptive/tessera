//! Luau's walker mappings, hooks and metadata, from languages/luau.ts at 4fdda779: Lua's hooks, with Luau's own
//! signature and `export type` reading.

mod luau_extractor;
mod luau_hooks;
mod luau_is_exported;
mod luau_language;
mod luau_metadata;
mod luau_signature;

pub use luau_extractor::LuauExtractor;

#[cfg(test)]
mod parse_luau_tests;
#[cfg(test)]
mod luau_extractor_tests;
#[cfg(test)]
mod luau_hooks_tests;
#[cfg(test)]
mod luau_is_exported_tests;
#[cfg(test)]
mod luau_language_tests;
#[cfg(test)]
mod luau_metadata_tests;
#[cfg(test)]
mod luau_signature_tests;
