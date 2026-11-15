//! `affected`: the test files that depend on changed files.

mod affected_command;
mod affected_filter_matcher;
mod affected_report;
mod collect_affected_tests;
mod normalize_index_path;
mod print_affected;
pub use affected_command::affected_command;
#[cfg(test)]
mod affected_command_tests;
#[cfg(test)]
mod affected_filter_matcher_tests;
#[cfg(test)]
mod affected_report_tests;
#[cfg(test)]
mod collect_affected_tests_tests;
#[cfg(test)]
mod normalize_index_path_tests;
#[cfg(test)]
mod print_affected_tests;
