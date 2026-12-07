//! `codegraph_callers`: the callers of a symbol (`handle_callers`): as the fork's `handleCallers` prints them
//! (`symbols::neighbour_answer`), or with `format` `json` as the CLI's callers JSON object (`callers_json`, over the
//! call-site rows `caller_rows` holds and `caller_rows_merge` merges) with its completeness and index state
//! (`callers_json_answer`).

mod caller_rows;
mod caller_rows_merge;
pub mod callers_definition;
mod callers_json;
mod callers_json_answer;
pub mod handle_callers;
pub use callers_definition::callers_definition;
pub use handle_callers::handle_callers;
#[cfg(test)]
mod caller_rows_merge_tests;
#[cfg(test)]
mod callers_definition_tests;
#[cfg(test)]
mod callers_json_tests;
