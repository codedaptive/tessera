//! `decode`: the layer and the layer's own row id of a layered row id.

use super::local_bits::LOCAL_BITS;

/// `(depth, local)` of an id `encode` made: the layer it came from and its SQLite row id there.
pub(in crate::database) fn decode(id: i64) -> (u32, i64) {
    let depth = u32::try_from(id >> LOCAL_BITS).unwrap_or(0);
    (depth, id & ((1 << LOCAL_BITS) - 1))
}
