//! `text`: a text value.

use crate::store::row::SqlValue;

/// `value` as a text value.
pub(in crate::store::row) fn text(value: &str) -> SqlValue {
    SqlValue::Text(value.to_string())
}
