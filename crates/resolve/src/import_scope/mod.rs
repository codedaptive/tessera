//! Import scope: a file's import mappings, and whether an import names a package from outside the repository,
//! shared by the passes that read them.

mod import_mappings_of;
mod is_out_of_repo_import;

pub(crate) use import_mappings_of::import_mappings_of;
pub(crate) use is_out_of_repo_import::is_out_of_repo_import;

#[cfg(test)]
mod import_mappings_of_tests;
#[cfg(test)]
mod is_out_of_repo_import_tests;
