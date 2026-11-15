//! `codegraph_status`: the index's health, as the fork's `handleStatus` prints it.

mod change_counts;
pub mod handle_status;
mod handle_status_result;
mod language_line;
mod parsed_by_language;
#[cfg(any(test, feature = "test-support"))]
pub mod handle_status_with_measure;
mod read_status_changes;
mod read_status_facts;
mod read_status_facts_with_measure;
mod render_status;
mod running_version_label;
pub mod status_definition;
mod status_facts;
pub use change_counts::ChangeCounts;
pub use handle_status::handle_status;
pub use read_status_facts::read_status_facts;
pub use render_status::render_status;
pub use status_definition::status_definition;
pub use status_facts::StatusFacts;
#[cfg(any(test, feature = "test-support"))]
pub use handle_status_with_measure::handle_status_with_measure;
#[cfg(test)]
mod handle_status_result_tests;
#[cfg(test)]
mod handle_status_tests;
#[cfg(test)]
mod handle_status_with_measure_tests;
#[cfg(test)]
mod language_line_tests;
#[cfg(test)]
mod parsed_by_language_tests;
#[cfg(test)]
mod running_version_label_tests;
#[cfg(test)]
mod read_status_changes_tests;
#[cfg(test)]
mod read_status_facts_tests;
#[cfg(test)]
mod read_status_facts_with_measure_tests;
#[cfg(test)]
mod render_status_tests;
#[cfg(test)]
mod status_definition_tests;

// The handler over a supplied measure serves only unit tests; runtime status measures through `handle_status`.
