//! `OrderedJson::entries`.

use super::ordered_json::OrderedJson;

impl OrderedJson {
    /// The entries of an object value, in file order.
    pub fn entries(&self) -> Option<&[(String, OrderedJson)]> {
        match self {
            OrderedJson::Object(entries) => Some(entries),
            _ => None,
        }
    }
}
