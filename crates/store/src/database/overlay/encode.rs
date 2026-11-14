//! `encode`: the layered row id of one layer's own row.

use super::local_bits::LOCAL_BITS;

/// The id of the row with SQLite row id `local` in the layer at `depth`: `(depth << 40) | local`. A base row's id
/// passes through unchanged, so every id of a layer at `depth` is at least `depth << 40` and above every id its
/// base hands out.
pub(in crate::database) fn encode(depth: u32, local: i64) -> i64 {
    (i64::from(depth) << LOCAL_BITS) | local
}
