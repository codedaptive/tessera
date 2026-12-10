//! The tools' open project: `IndexedProject`, the `ProjectHandle` the server's open-project table holds for an
//! indexed project, its openers (`open_indexed_project` for a plain index, `open_indexed_project_over` for a root over
//! its base stack), the seam from a handle back to it (`with_indexed_project`) and the stat of its index files
//! (`IndexStat`, `stat_index`). `IndexedProject` is also the symbol lookup's host (`SymbolLookupHost`): exact names
//! from the store, the node search on the store and its search sidecar.
//! `IndexedProject::open_overlay` opens an overlay over its base stack, top first, down to a full index: reads through
//! the graph's store answer the merged view, except the unlinked-references full-name read, which answers the overlay
//! file alone. Status answers with merged counts, the bottom index's sidecar flag, the overlay file's size and no
//! pending-changes figure. Search reads the bottom index's sidecar with the ids of the nodes the layers hold over it
//! (`layer_ids`) offered beside its hits. Both opens word a refusal with `database_open_error`.
//! Each opener has an `_in` form (`IndexedProject::open_in`, `IndexedProject::open_overlay_in`,
//! `open_indexed_project_in`, `open_indexed_project_over_in`) that opens the index, every layer's for an overlay, in
//! the data folder a request names (spec rule 39); the root-only forms read the server process's
//! data-folder variable (`CODEGRAPH_DIR`, `CCTING_DIR` once its lane renames it).
//! `IndexedProject::search_nodes`, `IndexedProject::search_nodes_js_limit` and
//! `IndexedProject::search_nodes_js_limit_raw_kind` share `search_nodes_limited`, which reads the current
//! `deprioritize` patterns per call to damp ranking without excluding matching paths.
//! `IndexedProject::has_base` says whether it is an overlay over a base.
//! `IndexedProject::read_state` runs a read of the project wholly within one state of its index (a `StateRead`).
//! `IndexedProject::stale_layer_states` gives the layer that is behind and an overlay stack's layer states when a
//! layer's pin no longer matches the layer below, so a tool answers the catch-up guidance in place of entries.
//! `IndexedProject::segment_matches` returns the segment vocabulary's names for prompt words, each verified against
//! the store as a `SegmentMatch` with its representative definition; explore's segment seeds are their names.

mod database_open_error;
#[cfg(test)]
mod database_open_error_tests;
mod index_stat;
mod indexed_project_context_segment_seeds;
mod indexed_project_segment_matches;
mod segment_match;
pub use segment_match::SegmentMatch;
mod indexed_project_context_search_nodes;
#[cfg(test)]
mod indexed_project_context_search_nodes_tests;
mod indexed_project_indexed_word_matches;
mod indexed_project_unseen_explore_names;
mod indexed_project_explore_miss_diagnostics;
mod explore_miss_diagnostics;
pub(crate) use explore_miss_diagnostics::ExploreMissDiagnostics;
mod indexed_project;
mod indexed_project_close;
mod indexed_project_context_exact_matches;
#[cfg(test)]
mod indexed_project_context_exact_matches_tests;
mod indexed_project_db_path;
mod indexed_project_deprioritized_paths;
#[cfg(test)]
mod indexed_project_deprioritized_paths_tests;
mod indexed_project_graph;
mod indexed_project_has_base;
mod indexed_project_layer_ids;
mod indexed_project_open;
mod indexed_project_open_at;
mod indexed_project_open_in;
mod indexed_project_open_overlay;
mod indexed_project_open_overlay_at;
mod indexed_project_open_overlay_in;
mod indexed_project_project_name_tokens;
mod indexed_project_read_state;
mod indexed_project_stale_layer_states;
#[cfg(test)]
mod indexed_project_project_name_tokens_tests;
mod indexed_project_opened_stat;
mod indexed_project_root;
mod indexed_project_search;
mod indexed_project_search_nodes;
mod indexed_project_search_nodes_limited;
mod indexed_project_search_nodes_js_limit;
mod indexed_project_search_nodes_js_limit_raw_kind;
mod indexed_project_symbol_lookup;
pub mod open_indexed_project;
pub mod open_indexed_project_in;
pub mod open_indexed_project_over;
pub mod open_indexed_project_over_in;
pub mod stat_index;
pub mod with_indexed_project;
pub use index_stat::IndexStat;
pub use indexed_project::IndexedProject;
pub use open_indexed_project::open_indexed_project;
pub use open_indexed_project_in::open_indexed_project_in;
pub use open_indexed_project_over::open_indexed_project_over;
pub use open_indexed_project_over_in::open_indexed_project_over_in;
pub use stat_index::stat_index;
pub use with_indexed_project::with_indexed_project;
#[cfg(any(test, feature = "test-support"))]
pub mod test_project;
#[cfg(test)]
mod indexed_project_db_path_tests;
#[cfg(test)]
mod indexed_project_open_tests;
#[cfg(test)]
mod indexed_project_opened_stat_tests;
#[cfg(test)]
mod indexed_project_root_tests;
#[cfg(test)]
mod indexed_project_search_nodes_tests;
#[cfg(test)]
mod indexed_project_search_tests;
#[cfg(test)]
mod stat_index_tests;
#[cfg(test)]
mod with_indexed_project_tests;
#[cfg(test)]
mod indexed_project_indexed_word_matches_tests;
#[cfg(test)]
mod indexed_project_segment_matches_tests;
#[cfg(test)]
mod indexed_project_search_nodes_js_limit_tests;
#[cfg(test)]
mod indexed_project_search_nodes_limited_tests;
