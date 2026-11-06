//! Identifier segments: the fork's identifier-segments.ts. Symbol names split into the words a person uses for them
//! in prose, and prose normalized into words to look those segments up with. Not used by `searchNodes`: it feeds
//! the name-segment vocabulary and explore's seeding.

mod extract_prose_candidates;
pub mod extract_segment_search_words;
mod nfd_base_pairs;
mod normalize_prose_word;
mod segment_lookup_variants;
mod split_identifier_segments;
pub use extract_prose_candidates::extract_prose_candidates;
pub use extract_segment_search_words::extract_segment_search_words;
pub use normalize_prose_word::normalize_prose_word;
pub use segment_lookup_variants::segment_lookup_variants;
pub use split_identifier_segments::split_identifier_segments;
#[cfg(test)]
mod extract_prose_candidates_tests;
#[cfg(test)]
mod extract_segment_search_words_tests;
#[cfg(test)]
mod normalize_prose_word_tests;
#[cfg(test)]
mod segment_lookup_variants_tests;
#[cfg(test)]
mod split_identifier_segments_tests;
