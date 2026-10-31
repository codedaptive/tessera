//! `PathRelevanceQuery::score`: the path half of the fork's `scorePathRelevance` (query-utils.ts:298-336).

use super::posix_basename::posix_basename;
use super::posix_dirname::posix_dirname;
use crate::tools::search::scoring::{is_test_file, PathRelevanceQuery};

/// The penalty for an off-target path (a test file for a query not about tests, or a deprioritized path).
const OFF_TARGET_PENALTY: i32 = 15;

impl PathRelevanceQuery {
    /// How well `file_path` matches the query: per word group, +10 × count when a sub-term is in the lowercased
    /// basename, then +5 × count when one is in the directory or else +3 × count when one is anywhere in the path.
    /// Then −15 once when the path is a test file (`is_test_file`) and the query is not about tests, or when the
    /// project `deprioritized` it (#982). Two asymmetries, both deliberate: a deprioritized path is docked even
    /// for a test query (the project said so; the test reading is only inferred), and a path that is both is docked
    /// once. 0 for a query with no words.
    pub fn score(&self, file_path: &str, deprioritized: bool) -> i32 {
        if self.empty {
            return 0;
        }
        let path_lower = file_path.to_lowercase();
        let file_name = posix_basename(file_path).to_lowercase();
        let dir_name = posix_dirname(file_path).to_lowercase();
        let mut score = 0;
        for (subtokens, count) in &self.words {
            let any_in = |text: &str| subtokens.iter().any(|t| text.contains(t.as_str()));
            if any_in(&file_name) {
                score += 10 * count;
            }
            if any_in(&dir_name) {
                score += 5 * count;
            } else if any_in(&path_lower) {
                score += 3 * count;
            }
        }
        if (!self.is_test_query && is_test_file(file_path)) || deprioritized {
            score -= OFF_TARGET_PENALTY;
        }
        score
    }
}
