//! `SearchReader::expand_prefix`.

use super::search_reader::SearchReader;
use super::terms_with_prefix::terms_with_prefix;

impl SearchReader {
    /// Every term in `search_terms` that starts with `prefix`, in order: FTS5's `"prefix"*` (the Kit has no prefix
    /// query and no vocabulary read, docs/MOOT-KIT-ISSUES.md item 8), a range read on the term key
    /// (`terms_with_prefix`). The table is read as it is now, with no generation check. A stale term (posted once,
    /// no longer by any live node) may be among them; it matches nothing.
    pub fn expand_prefix(&self, prefix: &str) -> Result<Vec<String>, String> {
        terms_with_prefix(self.rows.as_ref(), prefix)
    }
}
