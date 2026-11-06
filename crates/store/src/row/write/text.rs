//! `text`: a text value.

use crate::row::SqlValue;

/// `value` as a text value.
pub(in crate::row) fn text(value: &str) -> SqlValue {
    SqlValue::Text(value.to_string())
}
