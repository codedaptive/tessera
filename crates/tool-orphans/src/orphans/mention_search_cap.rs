//! `MENTION_SEARCH_CAP`: the hit cap of one batched text-mention search (fork orphans.ts `MENTION_SEARCH_CAP`).

/// The most hits one batched text-mention search keeps. The names a capped run leaves unsettled are searched again,
/// so coverage does not depend on the cap's size; a name searched alone keeps this many plus as many as the largest
/// own span of its unmentioned suspects can hold.
pub const MENTION_SEARCH_CAP: usize = 10_000;
