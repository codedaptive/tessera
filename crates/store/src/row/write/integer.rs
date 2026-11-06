//! `integer`: an integer value.

use crate::row::SqlValue;

/// `value` as an integer value.
pub(in crate::store::row) fn integer(value: impl Into<i64>) -> SqlValue {
    SqlValue::Integer(value.into())
}
