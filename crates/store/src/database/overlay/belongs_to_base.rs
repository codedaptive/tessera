//! `belongs_to_base`: whether a layered row id names a row below the layer that handed it out.

use super::local_bits::LOCAL_BITS;

/// Whether `id`, handed out by the layer at `depth`, names a row of its base rather than of the layer itself.
pub(in crate::database) fn belongs_to_base(depth: u32, id: i64) -> bool {
    id < i64::from(depth) << LOCAL_BITS
}
