//! `OrderedJson::is_object`.

use super::ordered_json::OrderedJson;

impl OrderedJson {
    /// Whether the value is an object.
    pub fn is_object(&self) -> bool {
        matches!(self, OrderedJson::Object(_))
    }
}
