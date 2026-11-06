//! Import specifiers to files (fork `import-resolver.ts`: `resolveImportPath` and what it calls), for the ES-module
//! family: relative specifiers, aliases (`paths`, `baseUrl`), workspace packages, emitted extensions (`./x.js` for
//! `x.ts`), index files and build output read as the source it is built from.

mod built_source_of;
mod built_sources_of;
mod declared_workspace_entry;
mod extensions_for;
mod find_source_for_emitted;
mod indexed_spelling;
mod indexed_target;
mod is_esm_language;
mod is_external_import;
mod own_config_candidates;
mod resolve_aliased_import;
mod resolve_from_own_config;
mod resolve_import_path;
mod resolve_relative_import;
mod try_with_extensions;

pub use is_esm_language::is_esm_language;
pub use is_external_import::is_external_import;
pub use resolve_import_path::resolve_import_path;

#[cfg(test)]
mod built_sources_of_tests;
#[cfg(test)]
mod extensions_for_tests;
#[cfg(test)]
mod find_source_for_emitted_tests;
#[cfg(test)]
mod indexed_spelling_tests;
#[cfg(test)]
mod indexed_target_tests;
#[cfg(test)]
mod is_external_import_tests;
#[cfg(test)]
mod own_config_candidates_tests;
#[cfg(test)]
mod resolve_aliased_import_tests;
#[cfg(test)]
mod resolve_from_own_config_tests;
#[cfg(test)]
mod resolve_import_path_tests;
#[cfg(test)]
mod resolve_relative_import_tests;
#[cfg(test)]
mod test_fixture;
#[cfg(test)]
mod try_with_extensions_tests;
