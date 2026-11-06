//! `codegraph_impact`: what changing a symbol reaches, as the fork's `handleImpact` prints it.

mod format_focused_impact;
mod format_impact;
pub mod handle_impact;
pub mod impact_definition;
pub(crate) use format_focused_impact::format_focused_impact;
pub use format_impact::format_impact;
pub use handle_impact::handle_impact;
pub use impact_definition::impact_definition;
#[cfg(test)]
mod format_focused_impact_tests;
#[cfg(test)]
mod format_impact_tests;
#[cfg(test)]
mod handle_impact_tests;
#[cfg(test)]
mod impact_definition_tests;
#[cfg(test)]
mod impact_focus_tests;
