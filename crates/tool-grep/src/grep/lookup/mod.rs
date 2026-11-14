//! The per-hit pure lookups.

mod enclosing_node;
mod is_line_only_language;
pub use enclosing_node::enclosing_node;
pub use is_line_only_language::is_line_only_language;
#[cfg(test)]
mod enclosing_node_tests;
#[cfg(test)]
mod is_line_only_language_tests;
