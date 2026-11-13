//! `FactsCache::imports`: a file's import names, asked once per file.

use super::FactsCache;

impl FactsCache<'_> {
    /// The names of the `import` nodes in `file` (fork `importsOf`).
    pub(crate) fn imports(&mut self, file: &str) -> &[String] {
        let facts = self.facts;
        self.imports_by_file.entry(file.to_string()).or_insert_with(|| facts.imports(file))
    }
}
