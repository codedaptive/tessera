//! Query paths: the fork's query-paths.ts, file-path recognition for explore queries. Spans that name files
//! (`src/routes/[id]/+page.svelte`, `chat-manager.ts`, `background-image-table`) are resolved against the indexed
//! file list and pinned, with their line references, instead of being shredded into words. Pure string work: the
//! two questions that need the disk or the index are asked of the caller (`QueryPathOptions`).

mod basename_stems;
pub mod extract_query_paths;
mod kebab_pass;
mod line_anchor_pass;
mod line_span;
mod lower_path_index;
mod lower_path_index_new;
mod normalize_span;
mod path_pass;
mod pin_state;
mod pin_state_pin;
mod pin_state_pinnable_matches;
mod query_line_anchor;
mod query_might_contain_paths;
mod query_path_extraction;
mod query_path_options;
mod query_set_aside_match;
mod query_symbol_tokens;
mod resolve_span;
mod slash_basename;
mod strip_wrapping;
pub use extract_query_paths::extract_query_paths;
pub use query_line_anchor::QueryLineAnchor;
pub use query_might_contain_paths::query_might_contain_paths;
pub use query_path_extraction::QueryPathExtraction;
pub use query_path_options::QueryPathOptions;
pub use query_set_aside_match::QuerySetAsideMatch;
#[cfg(test)]
mod basename_stems_tests;
#[cfg(test)]
mod extract_query_paths_tests;
#[cfg(test)]
mod kebab_pass_tests;
#[cfg(test)]
mod line_anchor_pass_tests;
#[cfg(test)]
mod line_span_tests;
#[cfg(test)]
mod lower_path_index_new_tests;
#[cfg(test)]
mod normalize_span_tests;
#[cfg(test)]
mod path_pass_tests;
#[cfg(test)]
mod pin_state_fixture;
#[cfg(test)]
mod pin_state_pin_tests;
#[cfg(test)]
mod pin_state_pinnable_matches_tests;
#[cfg(test)]
mod query_might_contain_paths_tests;
#[cfg(test)]
mod query_symbol_tokens_tests;
#[cfg(test)]
mod resolve_span_tests;
#[cfg(test)]
mod slash_basename_tests;
#[cfg(test)]
mod strip_wrapping_tests;
