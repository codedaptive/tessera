//! The `OrphansIo` over git, the project's files and the indexed-text search (fork index.ts `runOrphans`'s `io`), and
//! `ProjectIo`, the same reads with no diff for the Xiu answers.

mod mention_search_options;
mod orphans_io_over;
mod orphans_io_over_orphans_io;
mod project_io;
mod project_io_orphans_io;
mod search_hits;
mod search_project;
pub use mention_search_options::mention_search_options;
pub use orphans_io_over::OrphansIoOver;
pub use project_io::ProjectIo;
pub use search_hits::search_hits;
pub use search_project::search_project;
#[cfg(test)]
mod fake_vcs_tests;
#[cfg(test)]
mod mention_search_options_tests;
#[cfg(test)]
mod orphans_io_over_orphans_io_tests;
#[cfg(test)]
mod project_io_tests;
#[cfg(test)]
mod search_hits_tests;
#[cfg(test)]
mod search_project_tests;
