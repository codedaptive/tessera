//! Context assembly after retrieval: graph expansion, bounded code blocks and formatting.

mod append_context_edges;
use append_context_edges::append_context_edges;
mod build_call_paths_section;
pub use build_call_paths_section::build_call_paths_section;
mod build_context_options;
pub use build_context_options::BuildContextOptions;
mod build_context_options_default;
mod build_low_confidence_note;
pub use build_low_confidence_note::build_low_confidence_note;
mod build_task_context;
pub use build_task_context::build_task_context;
mod cap_context_subgraph;
use cap_context_subgraph::cap_context_subgraph;
mod code_block;
pub use code_block::CodeBlock;
mod context_common_words;
mod context_stats;
pub use context_stats::ContextStats;
mod expand_context;
pub use expand_context::expand_context;
mod extract_symbols_from_query;
pub use extract_symbols_from_query::extract_symbols_from_query;
pub mod find_relevant_context;
pub use find_relevant_context::find_relevant_context;
#[cfg(test)]
mod find_relevant_context_tests;
mod relevant_context;
pub use relevant_context::RelevantContext;
mod context_special_entries;
use context_special_entries::ContextSpecialEntries;
mod context_exact_matches;
use context_exact_matches::context_exact_matches;
#[cfg(test)]
mod context_exact_matches_tests;
mod context_prefix_matches;
use context_prefix_matches::context_prefix_matches;
#[cfg(test)]
mod context_prefix_matches_tests;
mod context_text_matches;
use context_text_matches::context_text_matches;
mod context_special_matches;
#[cfg(test)]
mod context_text_matches_tests;
use context_special_matches::context_special_matches;
mod context_rerank;
#[cfg(test)]
mod context_special_matches_tests;
use context_rerank::context_rerank;
mod context_camel_matches;
mod context_substring_matches;
use context_substring_matches::context_substring_matches;
#[cfg(test)]
mod context_rerank_tests;
#[cfg(test)]
mod context_substring_matches_tests;
use context_camel_matches::context_camel_matches;
#[cfg(test)]
mod context_camel_matches_tests;
mod resolve_context_imports;
use resolve_context_imports::resolve_context_imports;
#[cfg(test)]
mod context_retrieval_fixture;
mod find_relevant_context_options;
#[cfg(test)]
mod resolve_context_imports_tests;
pub use find_relevant_context_options::FindRelevantContextOptions;
mod find_relevant_context_options_default;
mod find_relevant_context_options_ordinary_node_kinds;
#[cfg(test)]
mod find_relevant_context_options_ordinary_node_kinds_tests;
mod find_relevant_context_options_text_node_kinds;
#[cfg(test)]
mod find_relevant_context_options_text_node_kinds_tests;
mod format_bytes;
pub use format_bytes::format_bytes;
mod format_context_as_json;
pub use format_context_as_json::format_context_as_json;
mod format_context_as_markdown;
pub use format_context_as_markdown::format_context_as_markdown;
mod low_confidence_marker;
pub use low_confidence_marker::LOW_CONFIDENCE_MARKER;
mod task_context;
pub use task_context::TaskContext;
#[cfg(test)]
mod append_context_edges_tests;
#[cfg(test)]
mod build_call_paths_section_tests;
#[cfg(test)]
mod build_context_options_default_tests;
#[cfg(test)]
mod build_low_confidence_note_tests;
#[cfg(test)]
mod build_task_context_tests;
#[cfg(test)]
mod cap_context_subgraph_tests;
#[cfg(test)]
mod expand_context_tests;
#[cfg(test)]
mod extract_symbols_from_query_tests;
#[cfg(test)]
mod find_relevant_context_options_default_tests;
#[cfg(test)]
mod format_bytes_tests;
#[cfg(test)]
mod format_context_as_json_tests;
#[cfg(test)]
mod format_context_as_markdown_tests;
