//! The tools' open project: `IndexedProject`, the `ProjectHandle` the server's open-project table holds for an
//! indexed project, its opener (`open_indexed_project`), the seam from a handle back to it (`with_indexed_project`)
//! and the stat of its index files (`IndexStat`, `stat_index`).

mod index_stat;
mod indexed_project;
mod indexed_project_close;
mod indexed_project_db_path;
mod indexed_project_graph;
mod indexed_project_open;
mod indexed_project_opened_stat;
mod indexed_project_root;
mod indexed_project_search;
mod open_indexed_project;
mod stat_index;
mod with_indexed_project;

pub use index_stat::IndexStat;
pub use indexed_project::IndexedProject;
pub use open_indexed_project::open_indexed_project;
pub use stat_index::stat_index;
pub use with_indexed_project::with_indexed_project;

#[cfg(test)]
pub(crate) mod test_project;

#[cfg(test)]
mod indexed_project_close_tests;
#[cfg(test)]
mod indexed_project_db_path_tests;
#[cfg(test)]
mod indexed_project_graph_tests;
#[cfg(test)]
mod indexed_project_open_tests;
#[cfg(test)]
mod indexed_project_opened_stat_tests;
#[cfg(test)]
mod indexed_project_root_tests;
#[cfg(test)]
mod indexed_project_search_tests;
#[cfg(test)]
mod open_indexed_project_tests;
#[cfg(test)]
mod stat_index_tests;
#[cfg(test)]
mod with_indexed_project_tests;
