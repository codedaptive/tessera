//! `flag`: a boolean written as 0 or 1.

use crate::store::row::SqlValue;

/// 1 when `value` is `Some(true)`, else 0 (the fork's `x ? 1 : 0`, which writes an unset flag as 0).
pub(in crate::store::row) fn flag(value: Option<bool>) -> SqlValue {
    SqlValue::Integer(i64::from(value == Some(true)))
}
