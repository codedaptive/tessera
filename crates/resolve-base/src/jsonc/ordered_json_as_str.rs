//! `OrderedJson::as_str`.

use super::ordered_json::OrderedJson;

impl OrderedJson {
    /// The text of a string value.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            OrderedJson::String(text) => Some(text),
            _ => None,
        }
    }
}
