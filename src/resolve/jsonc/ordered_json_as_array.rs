//! `OrderedJson::as_array`.

use super::ordered_json::OrderedJson;

impl OrderedJson {
    /// The items of an array value.
    pub fn as_array(&self) -> Option<&[OrderedJson]> {
        match self {
            OrderedJson::Array(items) => Some(items),
            _ => None,
        }
    }
}
