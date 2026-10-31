//! `optional_integer`: an optional integer value.

use super::integer::integer;
use crate::store::row::SqlValue;

/// `value` as an integer, or NULL for `None` (the fork's `x ?? null`).
pub(in crate::store::row) fn optional_integer(value: Option<impl Into<i64>>) -> SqlValue {
    value.map_or(SqlValue::Null, integer)
}
