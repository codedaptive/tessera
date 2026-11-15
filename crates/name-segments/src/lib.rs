//! name-segments (S-162), a leaf crate below `store` and `search`: the fork's `splitIdentifierSegments`. Search
//! will rank with it in place of its own copy (S-162 step b), and store will fill the `name_segment_vocab` table
//! with it (step c).

mod split_identifier_segments;
pub use split_identifier_segments::split_identifier_segments;
#[cfg(test)]
mod split_identifier_segments_tests;
