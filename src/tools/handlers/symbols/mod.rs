//! What the symbol tools share: definitions plus lookup notes for callers/callees/impact (`find_all_symbols`),
//! definitions without lookup notes for node (`find_symbol_matches`), the answer lines and headings, and the
//! common callers/callees traversal and answer (`neighbour_answer`).

mod definition_heading;
mod edge_label;
mod file_filter_note;
mod find_all_symbols;
mod find_symbol_matches;
mod format_node_list;
mod line_suffix;
mod neighbour_answer;
mod neighbour_nodes;
mod neighbour_side;
mod node_list_line;
mod outside_focus_lines;
mod symbol_matches;

pub use definition_heading::definition_heading;
pub use edge_label::edge_label;
pub use file_filter_note::file_filter_note;
pub use find_all_symbols::find_all_symbols;
pub use find_symbol_matches::find_symbol_matches;
pub use format_node_list::format_node_list;
pub use line_suffix::line_suffix;
pub use neighbour_answer::neighbour_answer;
pub(crate) use neighbour_nodes::neighbour_nodes;
pub use neighbour_side::NeighbourSide;
pub use node_list_line::node_list_line;
pub(crate) use outside_focus_lines::outside_focus_lines;
pub use symbol_matches::SymbolMatches;

#[cfg(test)]
mod definition_heading_tests;
#[cfg(test)]
mod edge_label_tests;
#[cfg(test)]
mod file_filter_note_tests;
#[cfg(test)]
mod find_all_symbols_failure_tests;
#[cfg(test)]
mod find_all_symbols_tests;
#[cfg(test)]
mod find_symbol_matches_tests;
#[cfg(test)]
mod format_node_list_tests;
#[cfg(test)]
mod line_suffix_tests;
#[cfg(test)]
mod neighbour_answer_tests;
#[cfg(test)]
mod neighbour_focus_tests;
#[cfg(test)]
mod neighbour_nodes_tests;
#[cfg(test)]
mod node_list_line_tests;
#[cfg(test)]
mod outside_focus_lines_tests;
