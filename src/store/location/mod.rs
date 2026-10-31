//! Where a project's index is on disk, and how it is discarded (the fork's `DATABASE_FILENAME`, `getDatabasePath`
//! and `removeDatabaseFiles` in `src/db/index.ts`, with the data-directory naming of `src/directory.ts` they use).

mod code_graph_dir_name;
mod code_graph_dir_name_for;
mod data_dir_names;
mod database_filename;
mod database_path;
mod remove_database_files;
mod sidecar_path;

pub(in crate::store) use data_dir_names::{DEFAULT_CODEGRAPH_DIR, WSL_CODEGRAPH_DIR};
pub use database_filename::DATABASE_FILENAME;
pub use database_path::database_path;
pub use remove_database_files::remove_database_files;
pub(in crate::store) use sidecar_path::sidecar_path;

#[cfg(test)]
mod code_graph_dir_name_for_tests;
#[cfg(test)]
mod code_graph_dir_name_tests;
#[cfg(test)]
mod database_path_tests;
#[cfg(test)]
mod remove_database_files_tests;
#[cfg(test)]
mod sidecar_path_tests;
