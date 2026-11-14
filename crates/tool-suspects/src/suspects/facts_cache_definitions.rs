//! `FactsCache::definitions`: a target name's definition count, asked once per (language, name).

use super::FactsCache;

impl FactsCache<'_> {
    /// Function and method nodes named `name` in `language` (fork `definitionsOf`).
    pub(crate) fn definitions(&mut self, name: &str, language: &str) -> usize {
        let facts = self.facts;
        *self
            .definitions_by_key
            .entry((language.to_string(), name.to_string()))
            .or_insert_with(|| facts.definitions(name, language))
    }
}
