//! Scoring: the fork's query-utils.ts and the rescoring arithmetic of `searchNodes` (queries.ts:1886-1904), so the
//! ranking step only plugs them in. `search_score` is one candidate's final score; the rest are its terms and the
//! helpers explore shares (`extract_search_terms`, `is_test_file`, `is_distinctive_identifier`, ...).

mod deprioritized_name_bonus_scale;
mod derive_project_name_tokens;
mod extract_search_terms;
mod is_distinctive_identifier;
mod is_stop_word;
mod is_test_file;
mod is_test_path;
mod kind_bonus;
mod name_match_bonus;
mod normalize_name_token;
mod path_relevance_query;
mod path_relevance_query_new;
mod path_relevance_query_score;
mod posix_basename;
mod posix_dirname;
mod score_path_relevance;
mod search_score;
mod split_camel_humps;
mod stem_variants;

pub use deprioritized_name_bonus_scale::DEPRIORITIZED_NAME_BONUS_SCALE;
pub use derive_project_name_tokens::derive_project_name_tokens;
pub use extract_search_terms::extract_search_terms;
pub use is_distinctive_identifier::is_distinctive_identifier;
pub use is_stop_word::is_stop_word;
pub use is_test_file::is_test_file;
pub use is_test_path::is_test_path;
pub use kind_bonus::kind_bonus;
pub use name_match_bonus::name_match_bonus;
pub use normalize_name_token::normalize_name_token;
pub use path_relevance_query::PathRelevanceQuery;
pub use score_path_relevance::score_path_relevance;
pub use search_score::search_score;
pub use stem_variants::stem_variants;

#[cfg(test)]
mod deprioritized_name_bonus_scale_tests;
#[cfg(test)]
mod derive_project_name_tokens_tests;
#[cfg(test)]
mod extract_search_terms_tests;
#[cfg(test)]
mod is_distinctive_identifier_tests;
#[cfg(test)]
mod is_stop_word_tests;
#[cfg(test)]
mod is_test_file_tests;
#[cfg(test)]
mod is_test_path_tests;
#[cfg(test)]
mod kind_bonus_tests;
#[cfg(test)]
mod name_match_bonus_tests;
#[cfg(test)]
mod normalize_name_token_tests;
#[cfg(test)]
mod path_relevance_query_new_tests;
#[cfg(test)]
mod path_relevance_query_score_tests;
#[cfg(test)]
mod posix_basename_tests;
#[cfg(test)]
mod posix_dirname_tests;
#[cfg(test)]
mod score_path_relevance_tests;
#[cfg(test)]
mod search_score_tests;
#[cfg(test)]
mod split_camel_humps_tests;
#[cfg(test)]
mod stem_variants_tests;
