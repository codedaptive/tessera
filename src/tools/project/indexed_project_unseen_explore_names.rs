//! Global absence is claimed only after exact-name and full-text prefix evidence, never from ranked top hits.

use std::sync::PoisonError;

use super::IndexedProject;
use crate::tools::search::js_length;

impl IndexedProject {
    pub(crate) fn unseen_explore_names(&self, names: &[String]) -> Result<Vec<String>, String> {
        let mut checked = Vec::new();
        for name in names.iter().filter(|n| !n.is_empty() && js_length(n) <= 128) {
            if !checked.contains(name) {
                checked.push(name.clone());
            }
            if checked.len() >= 16 {
                break;
            }
        }
        let mut unseen = Vec::new();
        for name in checked {
            let member = name.split("::").flat_map(|s| s.split('.')).last().unwrap_or("");
            let phrase = member.replace('"', "");
            if phrase.is_empty() {
                continue;
            }
            let exact = {
                let mut catalog = self.catalog.lock().unwrap_or_else(PoisonError::into_inner);
                catalog.refresh(self.graph.store())?;
                catalog.has_lower_name(member)
            };
            if exact {
                continue;
            }
            // A missing sidecar is an unavailable proof, not evidence that signatures/docstrings lack the word.
            if self.indexed_word_matches(&phrase, false, 1)?.is_some_and(|matches| matches.is_empty()) {
                unseen.push(name);
            }
        }
        Ok(unseen)
    }
}
