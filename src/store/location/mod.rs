//! Where a project's index is on disk, and how it is discarded (the fork's `DATABASE_FILENAME`, `getDatabasePath`
//! and `removeDatabaseFiles` in `src/db/index.ts`, with the data-directory naming of `src/directory.ts` they use).

mod code_graph_dir;
mod code_graph_dir_name;
mod code_graph_dir_name_for;
mod configured_code_graph_dir_name;
mod create_directory;
mod data_dir_names;
mod database_filename;
mod database_path;
mod default_codegraph_dir;
mod ensure_gitignore;
mod has_code_graph_schema;
mod has_foreign_db_file;
mod has_schemaless_db;
mod is_initialized;
mod probe_schema;
mod probe_wal;
mod remove_database_files;
mod remove_directory;
mod schema_probe_result;
mod sidecar_path;

pub use code_graph_dir::code_graph_dir;
pub use code_graph_dir_name::code_graph_dir_name;
pub use create_directory::create_directory;
pub(in crate::store) use data_dir_names::WSL_CODEGRAPH_DIR;
pub use database_filename::DATABASE_FILENAME;
pub use database_path::database_path;
pub use default_codegraph_dir::DEFAULT_CODEGRAPH_DIR;
pub use has_foreign_db_file::has_foreign_db_file;
pub use has_schemaless_db::has_schemaless_db;
pub use is_initialized::is_initialized;
pub(in crate::store) use probe_wal::probe_wal;
pub use remove_database_files::remove_database_files;
pub use remove_directory::remove_directory;

#[cfg(test)]
mod code_graph_dir_name_for_tests;
#[cfg(test)]
mod code_graph_dir_name_tests;
#[cfg(test)]
mod code_graph_dir_tests;
#[cfg(test)]
mod configured_code_graph_dir_name_tests;
#[cfg(test)]
mod create_directory_tests;
#[cfg(test)]
mod database_path_tests;
#[cfg(test)]
mod default_codegraph_dir_tests;
#[cfg(test)]
mod ensure_gitignore_tests;
#[cfg(test)]
mod has_code_graph_schema_tests;
#[cfg(test)]
mod has_foreign_db_file_tests;
#[cfg(test)]
mod has_schemaless_db_tests;
#[cfg(test)]
mod is_initialized_tests;
#[cfg(test)]
mod probe_schema_tests;
#[cfg(test)]
mod probe_wal_tests;
#[cfg(test)]
mod remove_database_files_tests;
#[cfg(test)]
mod remove_directory_tests;
#[cfg(test)]
mod schema_probe_result_tests;
#[cfg(test)]
mod sidecar_path_tests;
