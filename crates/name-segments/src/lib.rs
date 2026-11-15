//! name-segments (S-162), a leaf crate below `store` and `search`: the fork's `splitIdentifierSegments`, which
//! search ranks with and store fills the `name_segment_vocab` table with.

mod split_identifier_segments;
pub use split_identifier_segments::split_identifier_segments;
#[cfg(test)]
mod split_identifier_segments_tests;
