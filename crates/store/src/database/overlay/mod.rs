//! `LayeredStore`: an overlay store file stacked over a base (a full index or another overlay), pinned to the base
//! content revision it was built over, and `OverlayBase`, the sealed trait of what it can be stacked over. Its
//! lifecycle (create, open, pin, clear), its change stamps, the row ids it hands out, and its merged reads: the whole
//! read API answered over the stack, base rows the overlay hides (`ShadowedReads`) left out; and its writes, the whole
//! write API, which write only the overlay and answer what a single index answers after the same writes.
//! Past the 150-line limit by permission: it is the folder's bridge, one declaration per file.

mod base_pin;
mod clear_overlay;
mod copy_base_references;
mod copy_parked_base_references;
mod create;
mod delete_merged_edges;
mod drop_merged_file;
mod every_reference_kind;
mod hidden_rows;
mod in_place_references;
mod hide_base_edge;
mod hide_base_reference;
mod insert_or_ignore;
mod layered_catalog_reads;
mod layered_count_reads;
mod layered_edge_reads;
mod layered_edge_writes;
mod layered_file_reads;
mod layered_file_writes;
mod layered_index_layer;
mod layered_metadata_writes;
mod layered_node_reads;
mod layered_page;
mod layered_reference_reads;
mod layered_reference_writes;
mod layered_row_id;
mod layered_shadowed_reads;
mod layered_stats_reads;
mod layered_store;
mod layered_store_overlay_base;
mod layered_synthesis_writes;
mod merged_catalog_after;
mod merged_dominant_file;
mod merged_edges;
mod merged_prefix_matches;
mod merged_substring_matches;
mod merged_value_counts;
mod now_millis;
mod open;
mod overlay_base;
mod parked_base_references;
mod pending_in_place;
mod pin_base;
mod require_current_pin;
mod shadow_with_paths;
mod shadowed_paths;
mod shadowed_reads;
mod store_overlay_base;
mod tombstone_path;
mod visible_base_edge_keys;
mod visible_base_references;
mod write_merged_rows;
mod write_shadow;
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
#[cfg(test)]
mod layered_edge_writes_tests;
#[cfg(test)]
mod layered_file_writes_tests;
#[cfg(test)]
mod layered_metadata_writes_tests;
#[cfg(test)]
mod layered_reference_writes_tests;
#[cfg(test)]
mod layered_store_equality_tests;
#[cfg(test)]
mod copy_base_references_tests;
#[cfg(test)]
mod copy_parked_base_references_tests;
#[cfg(test)]
mod delete_merged_edges_tests;
#[cfg(test)]
mod drop_merged_file_tests;
#[cfg(test)]
mod every_reference_kind_tests;
#[cfg(test)]
mod hide_base_edge_tests;
#[cfg(test)]
mod hide_base_reference_tests;
#[cfg(test)]
mod insert_or_ignore_tests;
#[cfg(test)]
mod layered_synthesis_writes_tests;
#[cfg(test)]
mod parked_base_references_tests;
#[cfg(test)]
mod shadow_with_paths_tests;
#[cfg(test)]
mod tombstone_path_tests;
#[cfg(test)]
mod visible_base_edge_keys_tests;
#[cfg(test)]
mod visible_base_references_tests;
#[cfg(test)]
mod write_merged_rows_tests;
#[cfg(test)]
mod write_shadow_tests;
#[cfg(test)]
mod in_place_references_tests;
#[cfg(test)]
mod pending_in_place_tests;
