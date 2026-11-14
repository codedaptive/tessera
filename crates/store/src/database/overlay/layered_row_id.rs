//! `layered_row_id`: the row ids a `LayeredStore` hands out, which tell its own rows from its base's.

/// Low bits that hold a layer's own SQLite row id; the bits above hold the layer's depth. 2^40 rows (about 10^12)
/// is far beyond any one index, and depth 1..=8388607 still fits an `i64` above them.
const LOCAL_BITS: u32 = 40;

/// The id of the row with SQLite row id `local` in the layer at `depth`: `(depth << 40) | local`. A base row's id
/// passes through unchanged, so every id of a layer at `depth` is at least `depth << 40` and above every id its
/// base hands out.
pub(in crate::database) fn encode(depth: u32, local: i64) -> i64 {
    (i64::from(depth) << LOCAL_BITS) | local
}

/// `(depth, local)` of an id `encode` made: the layer it came from and its SQLite row id there.
pub(in crate::database) fn decode(id: i64) -> (u32, i64) {
    let depth = u32::try_from(id >> LOCAL_BITS).unwrap_or(0);
    (depth, id & ((1 << LOCAL_BITS) - 1))
}

/// Whether `id`, handed out by the layer at `depth`, names a row of its base rather than of the layer itself.
pub(in crate::database) fn belongs_to_base(depth: u32, id: i64) -> bool {
    id < i64::from(depth) << LOCAL_BITS
}
