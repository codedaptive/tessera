//! name-segments (S-162), a leaf crate below `store` and `search`: the fork's `splitIdentifierSegments`. Search
//! ranks with it (S-162 step b); store will fill the `name_segment_vocab` table with it (step c).

mod split_identifier_segments;
pub use split_identifier_segments::split_identifier_segments;
#[cfg(test)]
mod split_identifier_segments_tests;
