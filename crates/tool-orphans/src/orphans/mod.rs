//! The orphan rules (fork orphans.ts and index.ts `runOrphans`): which symbols a diff added, and which of them
//! nothing in the index uses, over two seams, the index (`OrphansStore`) and the file texts and text search
//! (`OrphansIo`).
//!
//! Lead allowance (tools-orphans): a bridge allowed past 150 lines because it only declares and re-exports this
//! folder's files and declares their test siblings (small-files rules 3 and 5): about half of its code lines are 52
//! test-only declarations, two lines each.

mod added_symbols;
mod base_required;
mod cached_nodes;
mod candidate_kinds;
mod certain_name_match;
mod classify;
mod conforming_types;
mod contains_word;
mod counted_uses;
mod escape_name;
mod exclusion;
mod exclusion_kind;
mod external_by_type;
mod external_requirements;
mod failed_ref;
mod file_lines;
mod file_parse;
mod file_text;
mod find_orphans;
mod has_attribute;
mod has_mark;
mod hit_lines;
mod implementation_kind;
mod implementation_of;
mod implements_indexed;
mod incoming_use;
mod inside_of;
mod is_entry;
mod is_guess;
mod is_ident_char;
mod is_test;
mod language_key;
mod last_segment;
mod load_ancestors;
mod load_containers;
mod load_uses;
mod low_confidence;
mod mark_site;
mod member_check;
mod member_check_kind;
mod member_kinds;
mod mention_batches;
mod mention_check;
mod mention_pattern;
mod mention_pattern_bytes;
mod mention_pattern_bytes_const;
mod mention_search_cap;
mod names_in_line;
mod node_detail;
mod orphan_node;
mod orphans_answer;
mod orphans_error;
mod orphans_error_display;
mod orphans_error_from_store_error;
mod orphans_completeness;
mod orphans_io;
mod orphans_store;
mod outside_count;
mod prepare_run;
mod ref_rank;
mod run_orphans;
mod run_state;
mod run_state_new;
mod search_hits;
mod search_once;
mod span;
mod span_lines;
mod suspect;
mod swift_group;
mod text_hit;
mod type_kinds;
mod unresolved_check;
mod used_container;
mod with_details;

pub mod orphaned_by;
pub mod reach;
pub mod references;

pub use base_required::base_required;
pub use candidate_kinds::CANDIDATE_KINDS;
pub use certain_name_match::CERTAIN_NAME_MATCH;
pub use contains_word::contains_word;
pub use external_requirements::external_requirements;
pub use failed_ref::FailedRef;
pub use find_orphans::find_orphans;
pub use has_attribute::has_attribute;
pub use incoming_use::IncomingUse;
pub use is_guess::is_guess;
pub use language_key::language_key;
pub use last_segment::last_segment;
pub use low_confidence::LOW_CONFIDENCE;
pub use mention_batches::mention_batches;
pub use mention_pattern::mention_pattern;
pub use mention_pattern_bytes::mention_pattern_bytes;
pub use mention_pattern_bytes_const::MENTION_PATTERN_BYTES;
pub use mention_search_cap::MENTION_SEARCH_CAP;
pub use node_detail::NodeDetail;
pub use orphan_node::OrphanNode;
pub use orphans_answer::OrphansAnswer;
pub use orphans_error::OrphansError;
pub use orphans_io::OrphansIo;
pub use orphans_store::OrphansStore;
pub use ref_rank::ref_rank;
pub use run_orphans::run_orphans;
pub use search_hits::SearchHits;
pub use text_hit::TextHit;

#[cfg(test)]
mod added_symbols_tests;
#[cfg(test)]
mod base_required_tests;
#[cfg(test)]
mod cached_nodes_tests;
#[cfg(test)]
mod classify_tests;
#[cfg(test)]
mod conforming_types_tests;
#[cfg(test)]
mod contains_word_tests;
#[cfg(test)]
mod counted_uses_tests;
#[cfg(test)]
mod escape_name_tests;
#[cfg(test)]
mod exclusion_tests;
#[cfg(test)]
mod external_by_type_tests;
#[cfg(test)]
mod external_requirements_tests;
#[cfg(test)]
mod fake_file_reads_tests;
#[cfg(test)]
mod fake_orphans_io_tests;
#[cfg(test)]
mod fake_orphans_store_tests;
#[cfg(test)]
mod fake_vcs_tests;
#[cfg(test)]
mod file_lines_tests;
#[cfg(test)]
mod file_parse_tests;
#[cfg(test)]
mod file_text_tests;
#[cfg(test)]
mod find_orphans_tests;
#[cfg(test)]
mod has_attribute_tests;
#[cfg(test)]
mod has_mark_tests;
#[cfg(test)]
mod implementation_of_tests;
#[cfg(test)]
mod implements_indexed_tests;
#[cfg(test)]
mod inside_of_tests;
#[cfg(test)]
mod is_entry_tests;
#[cfg(test)]
mod is_guess_tests;
#[cfg(test)]
mod is_ident_char_tests;
#[cfg(test)]
mod is_test_tests;
#[cfg(test)]
mod language_key_tests;
#[cfg(test)]
mod last_segment_tests;
#[cfg(test)]
mod load_ancestors_tests;
#[cfg(test)]
mod load_containers_tests;
#[cfg(test)]
mod load_uses_tests;
#[cfg(test)]
mod member_check_tests;
#[cfg(test)]
mod mention_batches_tests;
#[cfg(test)]
mod mention_check_tests;
#[cfg(test)]
mod mention_pattern_bytes_tests;
#[cfg(test)]
mod mention_pattern_tests;
#[cfg(test)]
mod names_in_line_tests;
#[cfg(test)]
mod orphans_error_display_tests;
#[cfg(test)]
mod orphans_error_from_store_error_tests;
#[cfg(test)]
mod outside_count_tests;
#[cfg(test)]
mod prepare_run_tests;
#[cfg(test)]
mod ref_rank_tests;
#[cfg(test)]
mod run_orphans_tests;
#[cfg(test)]
mod run_state_new_tests;
#[cfg(test)]
mod search_once_tests;
#[cfg(test)]
mod span_lines_tests;
#[cfg(test)]
mod swift_group_tests;
#[cfg(test)]
mod unresolved_check_tests;
#[cfg(test)]
mod used_container_tests;
#[cfg(test)]
mod with_details_tests;
