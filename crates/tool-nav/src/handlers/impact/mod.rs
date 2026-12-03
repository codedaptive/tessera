//! `codegraph_impact`: what changing a symbol reaches, as the fork's `handleImpact` prints it.

mod format_focused_impact;
pub mod handle_impact;
mod impact_completeness;
pub mod impact_definition;
mod uncertain_entries;
pub(crate) use format_focused_impact::format_focused_impact;
pub use handle_impact::handle_impact;
pub use impact_completeness::impact_completeness;
pub use impact_definition::impact_definition;
pub(crate) use uncertain_entries::uncertain_entries;
#[cfg(test)]
mod format_focused_impact_tests;
#[cfg(test)]
mod impact_definition_tests;
#[cfg(test)]
mod uncertain_entries_tests;
