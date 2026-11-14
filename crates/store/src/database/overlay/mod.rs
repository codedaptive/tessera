//! `LayeredStore`: an overlay store file stacked over a base (a full index or another overlay), pinned to the base
//! content revision it was built over, and `OverlayBase`, the sealed trait of what it can be stacked over. Its
//! lifecycle (create, open, pin, clear), its change stamps, the row ids it hands out, and its merged reads: the whole
//! read API answered over the stack, base rows the overlay hides (`ShadowedReads`) left out.

mod base_pin;
mod clear_overlay;
mod create;
mod hidden_rows;
mod layered_catalog_reads;
mod layered_count_reads;
mod layered_edge_reads;
mod layered_file_reads;
mod layered_index_layer;
mod layered_node_reads;
mod layered_page;
mod layered_reference_reads;
mod layered_row_id;
mod layered_shadowed_reads;
mod layered_stats_reads;
mod layered_store;
mod layered_store_overlay_base;
mod merged_catalog_after;
mod merged_dominant_file;
mod merged_edges;
mod merged_prefix_matches;
mod merged_substring_matches;
mod merged_value_counts;
mod now_millis;
mod open;
mod overlay_base;
mod pin_base;
mod require_current_pin;
mod shadowed_paths;
mod shadowed_reads;
mod store_overlay_base;
pub use layered_store::LayeredStore;
pub use overlay_base::OverlayBase;
#[cfg(test)]
mod base_pin_tests;
#[cfg(test)]
mod clear_overlay_tests;
#[cfg(test)]
mod create_tests;
#[cfg(test)]
mod layered_index_layer_tests;
#[cfg(test)]
mod layered_row_id_tests;
#[cfg(test)]
mod now_millis_tests;
#[cfg(test)]
mod open_tests;
#[cfg(test)]
mod pin_base_tests;
#[cfg(test)]
mod require_current_pin_tests;
#[cfg(test)]
mod store_overlay_base_tests;
#[cfg(test)]
mod hidden_rows_tests;
#[cfg(test)]
mod layered_page_tests;
#[cfg(test)]
mod layered_shadowed_reads_tests;
#[cfg(test)]
mod merged_dominant_file_tests;
#[cfg(test)]
mod merged_edges_tests;
#[cfg(test)]
mod merged_prefix_matches_tests;
#[cfg(test)]
mod merged_substring_matches_tests;
#[cfg(test)]
mod merged_value_counts_tests;
#[cfg(test)]
mod shadowed_paths_tests;
#[cfg(test)]
mod shadowed_reads_tests;
#[cfg(test)]
mod layered_catalog_reads_tests;
#[cfg(test)]
mod layered_count_reads_tests;
#[cfg(test)]
mod layered_edge_reads_tests;
#[cfg(test)]
mod layered_file_reads_tests;
#[cfg(test)]
mod layered_node_reads_tests;
#[cfg(test)]
mod layered_reference_reads_tests;
#[cfg(test)]
mod layered_stale_reads_tests;
#[cfg(test)]
mod layered_stats_reads_tests;
#[cfg(test)]
mod layered_store_overlay_base_tests;
#[cfg(test)]
mod layered_three_deep_tests;
#[cfg(test)]
mod overlay_fixture_tests;
