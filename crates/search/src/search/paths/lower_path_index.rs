//! `LowerPathIndex`: the fork's `lowerToOriginal` map, the lowercased view of the indexed paths.

use std::collections::HashMap;

/// Indexed paths by lowercased path, in first-insertion order. On a case-colliding pair the last spelling wins and
/// keeps the first one's place, as a JavaScript `Map` does.
pub(super) struct LowerPathIndex {
    /// (lowercased, original) pairs in order.
    pub(super) entries: Vec<(String, String)>,
    /// Lowercased path to its place in `entries`.
    pub(super) by_lower: HashMap<String, usize>,
}
