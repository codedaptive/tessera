//! Import scope: whether an import names a package from outside the repository, shared by the passes that read it.

mod is_out_of_repo_import;

pub(crate) use is_out_of_repo_import::is_out_of_repo_import;

#[cfg(test)]
mod is_out_of_repo_import_tests;
