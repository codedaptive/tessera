//! Discovery without git: the directory walk, the files `include` forces in, and the path helpers both
//! enumeration paths share. `is_codegraph_data_dir` is public (sync's watcher uses the same rule); the rest are
//! discovery-internal.

mod collect_included_files;
mod include_static_roots;
mod is_codegraph_data_dir;
mod normalize_path;
mod relative_path;
mod scan_directory_walk;
mod unique_paths;
mod unique_paths_insert;

pub(in crate::extract::discover) use collect_included_files::collect_included_files;
pub(in crate::extract::discover) use include_static_roots::include_static_roots;
pub use is_codegraph_data_dir::is_codegraph_data_dir;
pub(in crate::extract::discover) use normalize_path::normalize_path;
pub(in crate::extract::discover) use relative_path::relative_path;
pub(in crate::extract::discover) use scan_directory_walk::scan_directory_walk;
pub(in crate::extract::discover) use unique_paths::UniquePaths;

#[cfg(test)]
mod collect_included_files_tests;
#[cfg(test)]
mod include_static_roots_tests;
#[cfg(test)]
mod is_codegraph_data_dir_tests;
#[cfg(test)]
mod normalize_path_tests;
#[cfg(test)]
mod relative_path_tests;
#[cfg(test)]
mod scan_directory_walk_tests;
#[cfg(test)]
mod unique_paths_tests;
#[cfg(test)]
mod unique_paths_insert_tests;
