//! Two distinct store-vocabulary signals gate standalone Vue store collections.

use super::super::ExtractorContext;
use std::collections::HashSet;

impl ExtractorContext<'_> {
    pub(crate) fn looks_like_vue_store_file(&self) -> bool {
        let Ok(re) = regex::Regex::new(
            r"\bdefineStore\b|\bcreateStore\b|\bVuex\b|\bmutations\b|\bactions\b|\bgetters\b|\bnamespaced\b",
        ) else {
            return false;
        };
        re.find_iter(self.source)
            .map(|m| m.as_str())
            .collect::<HashSet<_>>()
            .len()
            >= 2
    }
}
