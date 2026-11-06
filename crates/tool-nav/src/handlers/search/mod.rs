//! `codegraph_search`: the node search by name, as the fork's `handleSearch` prints it. `search_hits` is the hits
//! before their text.

mod format_search_results;
pub mod handle_search;
mod scoped_search_hits;
pub mod search_definition;
mod search_hits;
pub use format_search_results::format_search_results;
pub use handle_search::handle_search;
pub(crate) use scoped_search_hits::scoped_search_hits;
pub use search_definition::search_definition;
pub use search_hits::search_hits;
#[cfg(test)]
mod format_search_results_tests;
#[cfg(test)]
mod handle_search_tests;
#[cfg(test)]
mod scoped_search_hits_tests;
#[cfg(test)]
mod search_definition_tests;
#[cfg(test)]
mod search_hits_tests;
