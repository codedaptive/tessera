//! `codegraph_callers`: the callers of a symbol, as the fork's `handleCallers` prints them (`symbols::neighbour_answer`).

pub mod callers_definition;
pub mod handle_callers;
pub use callers_definition::callers_definition;
pub use handle_callers::handle_callers;
#[cfg(test)]
mod callers_definition_tests;
#[cfg(test)]
mod handle_callers_tests;
