//! `InsertionMap`'s empty value.

use super::InsertionMap;

// Written by hand: a derive would demand `V: Default` for an empty map.
impl<V> Default for InsertionMap<V> {
    fn default() -> Self {
        Self { entries: Vec::new() }
    }
}
