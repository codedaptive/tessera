//! Suspect call edges: candidate rows read from the store (`candidate_rows`, `StoreFacts`, `find_suspects`), flags, scores,
//! ranking, and the text and JSON reports.

mod candidate_row;
mod candidate_rows;
mod cargo_member;
mod cargo_members;
mod compare_code_units;
mod compare_edges;
mod compare_targets;
mod confidence_json;
mod edge_flags;
mod facts_cache;
mod facts_cache_definitions;
mod facts_cache_imports;
mod facts_cache_new;
mod find_suspects;
mod format_suspects;
mod missing_import;
mod module_of;
mod rank_suspects;
mod rust_crate;
mod store_facts;
mod store_facts_new;
mod store_facts_suspect_facts;
mod store_facts_take_error;
mod suspect;
mod suspect_edge;
mod suspect_facts;
mod suspect_flag;
mod suspect_flag_as_str;
mod suspect_flag_weight;
mod suspect_options;
mod suspect_options_default;
mod suspects_json_text;
mod suspects_to_json;
pub use candidate_row::CandidateRow;
pub use candidate_rows::candidate_rows;
pub use find_suspects::find_suspects;
pub use format_suspects::format_suspects;
pub use rank_suspects::rank_suspects;
pub use store_facts::StoreFacts;
pub use suspect::Suspect;
pub use suspect_edge::SuspectEdge;
pub use suspect_facts::SuspectFacts;
pub use suspect_flag::SuspectFlag;
pub use suspect_options::SuspectOptions;
pub use suspects_json_text::suspects_json_text;
pub use suspects_to_json::suspects_to_json;
use cargo_member::CargoMember;
use cargo_members::cargo_members;
use compare_code_units::compare_code_units;
use compare_edges::compare_edges;
use compare_targets::compare_targets;
use confidence_json::confidence_json;
use edge_flags::edge_flags;
use facts_cache::FactsCache;
use missing_import::missing_import;
use module_of::module_of;
use rust_crate::rust_crate;

#[cfg(test)]
pub(crate) mod test_reads;
#[cfg(test)]
mod candidate_rows_tests;
#[cfg(test)]
mod store_facts_new_tests;
#[cfg(test)]
mod store_facts_suspect_facts_tests;
#[cfg(test)]
mod store_facts_take_error_tests;
#[cfg(test)]
mod find_suspects_tests;
#[cfg(test)]
mod test_facts;
#[cfg(test)]
mod test_suspect;

#[cfg(test)]
mod cargo_members_tests;
#[cfg(test)]
mod compare_code_units_tests;
#[cfg(test)]
mod compare_edges_tests;
#[cfg(test)]
mod compare_targets_tests;
#[cfg(test)]
mod confidence_json_tests;
#[cfg(test)]
mod edge_flags_tests;
#[cfg(test)]
mod facts_cache_definitions_tests;
#[cfg(test)]
mod facts_cache_imports_tests;
#[cfg(test)]
mod facts_cache_new_tests;
#[cfg(test)]
mod format_suspects_tests;
#[cfg(test)]
mod missing_import_tests;
#[cfg(test)]
mod module_of_tests;
#[cfg(test)]
mod rank_suspects_tests;
#[cfg(test)]
mod rust_crate_tests;
#[cfg(test)]
mod suspect_flag_as_str_tests;
#[cfg(test)]
mod suspect_flag_tests;
#[cfg(test)]
mod suspect_flag_weight_tests;
#[cfg(test)]
mod suspect_options_default_tests;
#[cfg(test)]
mod suspects_json_text_tests;
#[cfg(test)]
mod suspects_to_json_tests;
