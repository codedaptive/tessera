//! `LOCAL_BITS`: where a layered row id splits into the layer's depth and its own row id.

/// Low bits that hold a layer's own SQLite row id; the bits above hold the layer's depth. 2^40 rows (about 10^12)
/// is far beyond any one index, and depth 1..=8388607 still fits an `i64` above them. The row ids a `LayeredStore`
/// hands out are made by `encode`, split by `decode` and placed by `belongs_to_base`.
pub(in crate::database) const LOCAL_BITS: u32 = 40;
