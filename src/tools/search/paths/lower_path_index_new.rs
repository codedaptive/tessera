//! `LowerPathIndex::new`.

use std::collections::HashMap;

use super::lower_path_index::LowerPathIndex;

impl LowerPathIndex {
    /// The lowercased view of `paths`.
    pub(super) fn new(paths: &[String]) -> LowerPathIndex {
        let mut entries: Vec<(String, String)> = Vec::with_capacity(paths.len());
        let mut by_lower: HashMap<String, usize> = HashMap::with_capacity(paths.len());
        for p in paths {
            let lower = p.to_lowercase();
            match by_lower.get(&lower) {
                Some(&i) => entries[i].1 = p.clone(),
                None => {
                    by_lower.insert(lower.clone(), entries.len());
                    entries.push((lower, p.clone()));
                }
            }
        }
        LowerPathIndex { entries, by_lower }
    }
}
