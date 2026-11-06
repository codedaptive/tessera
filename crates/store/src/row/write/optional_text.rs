//! `optional_text`: an optional text value.

use super::text::text;
use crate::store::row::SqlValue;

/// `value` as text, or NULL for `None` (the fork's `x ?? null`). An empty string stays an empty string.
pub(in crate::store::row) fn optional_text(value: Option<&str>) -> SqlValue {
    value.map_or(SqlValue::Null, text)
}
