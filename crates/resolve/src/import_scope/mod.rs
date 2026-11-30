//! Import scope: a file's import mappings, whether an import names a package from outside the repository,
//! whether a file binds a name from one, and whether a JS reference names such a binding, shared by the passes that
//! read them.

mod import_mappings_of;
mod is_js_out_of_repo_ref;
mod is_out_of_repo_binding;
mod is_out_of_repo_import;

pub(crate) use import_mappings_of::import_mappings_of;
pub(crate) use is_js_out_of_repo_ref::is_js_out_of_repo_ref;
pub(crate) use is_out_of_repo_binding::is_out_of_repo_binding;
pub(crate) use is_out_of_repo_import::is_out_of_repo_import;

#[cfg(test)]
mod import_mappings_of_tests;
#[cfg(test)]
mod is_js_out_of_repo_ref_tests;
#[cfg(test)]
mod is_out_of_repo_binding_tests;
#[cfg(test)]
mod is_out_of_repo_import_tests;
