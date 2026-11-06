//! tool-grep's modules from the tools lane.

mod check_paths;
mod file_matches_row;
mod path_checks;
pub(crate) use check_paths::check_paths;
pub use file_matches_row::file_matches_row;
pub(crate) use path_checks::PathChecks;
#[cfg(test)]
mod check_paths_tests;
#[cfg(test)]
mod file_matches_row_tests;
