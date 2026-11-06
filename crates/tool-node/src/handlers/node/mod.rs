//! `codegraph_node`: one symbol's place, source and trail, every definition of an ambiguous name, or a file read
//! like the Read tool, as the fork's `handleNode` and `handleFileView` print them.

mod container_kinds;
mod container_outline;
mod dependents_summary;
mod file_lookup;
mod file_symbol_map;
mod format_node_details;
mod format_trail;
mod handle_file_view;
mod handle_node;
mod handle_node_js_offset;
mod is_config_language;
mod is_config_leaf_node;
mod is_file_stale_on_disk;
mod js_whole_number;
mod narrow_matches;
mod node_args;
mod node_code;
mod node_definition;
mod number_source_lines;
mod numbered_file_text;
mod read_node_args;
mod render_definitions;
mod render_node_section;
mod resolve_indexed_file;
mod stale_node_section;

pub use container_kinds::CONTAINER_KINDS;
pub use container_outline::container_outline;
pub use dependents_summary::dependents_summary;
pub use file_lookup::FileLookup;
pub use file_symbol_map::file_symbol_map;
pub use format_node_details::format_node_details;
pub use format_trail::format_trail;
pub use handle_file_view::handle_file_view;
pub use handle_node::handle_node;
pub use handle_node_js_offset::handle_node_js_offset;
pub use is_config_language::is_config_language;
pub use is_config_leaf_node::is_config_leaf_node;
pub use is_file_stale_on_disk::is_file_stale_on_disk;
pub use narrow_matches::narrow_matches;
pub use node_args::NodeArgs;
pub use node_code::node_code;
pub use node_definition::node_definition;
pub use number_source_lines::number_source_lines;
pub use numbered_file_text::numbered_file_text;
pub use read_node_args::read_node_args;
pub use render_definitions::render_definitions;
pub use render_node_section::render_node_section;
pub use resolve_indexed_file::resolve_indexed_file;
pub use stale_node_section::stale_node_section;

#[cfg(test)]
mod container_outline_tests;
#[cfg(test)]
mod dependents_summary_tests;
#[cfg(test)]
mod file_symbol_map_tests;
#[cfg(test)]
mod format_node_details_tests;
#[cfg(test)]
mod format_trail_tests;
#[cfg(test)]
mod handle_file_view_tests;
#[cfg(test)]
mod handle_node_tests;
#[cfg(test)]
mod handle_node_js_offset_tests;
#[cfg(test)]
mod js_whole_number_tests;
#[cfg(test)]
mod is_config_language_tests;
#[cfg(test)]
mod is_config_leaf_node_tests;
#[cfg(test)]
mod is_file_stale_on_disk_tests;
#[cfg(test)]
mod narrow_matches_tests;
#[cfg(test)]
mod node_code_tests;
#[cfg(test)]
mod node_definition_tests;
#[cfg(test)]
mod number_source_lines_tests;
#[cfg(test)]
mod numbered_file_text_tests;
#[cfg(test)]
mod read_node_args_tests;
#[cfg(test)]
mod render_definitions_tests;
#[cfg(test)]
mod render_node_section_tests;
#[cfg(test)]
mod resolve_indexed_file_tests;
#[cfg(test)]
mod stale_node_section_tests;
