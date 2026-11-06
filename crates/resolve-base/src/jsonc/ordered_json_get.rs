//! `OrderedJson::get`.

use super::ordered_json::OrderedJson;

impl OrderedJson {
    /// The value of an object's key; `None` for a missing key or a value that is not an object.
    pub fn get(&self, key: &str) -> Option<&OrderedJson> {
        self.entries()?
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }
}
