//! `coordinate`: an edge's optional line or column.

use crate::row::SqlValue;
use crate::row::ABSENT_COORDINATE;

/// `value` as an integer, or `ABSENT_COORDINATE` for `None`.
pub(in crate::store::row) fn coordinate(value: Option<u32>) -> SqlValue {
    SqlValue::Integer(value.map_or(ABSENT_COORDINATE, i64::from))
}
