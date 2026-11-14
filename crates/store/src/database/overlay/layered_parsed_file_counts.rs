//! `LayeredStore::layered_parsed_file_counts`: `(language, files, parsed)` over a stack.

use ::shared::{Language, NodeKind};

use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;

impl LayeredStore {
    /// The base's counts, less each base file at a path the overlay shadows (one `file_by_path` per shadowed path:
    /// the hidden edges and references `hidden_rows` would also read do not bear on these counts), plus the
    /// overlay's; languages left with no file are dropped, the rest ordered by the language's text as
    /// `Store::parsed_file_counts` is. A hidden base file was parsed when its `node_count > 1` or a base node other
    /// than its file node lies in it (`ShadowedReads::nodes`), the rule `Store::parsed_file_counts` counts by.
    /// Known limit: a base node the overlay replaces at another path (`ShadowedReads::replaced`: one id at two paths,
    /// which only a synthetic id can be) leaves its base file, which the overlay does not shadow, counted as parsed
    /// through that node, where a single index has moved the node away.
    pub(super) fn layered_parsed_file_counts(&self) -> Result<Vec<(Language, usize, usize)>, StoreError> {
        let shadow = self.shadowed_reads()?;
        let mut counts = self.base.parsed_file_counts()?;
        for path in &shadow.paths {
            let Some(file) = self.base.file_by_path(path)? else { continue };
            let parsed = file.node_count > 1
                || shadow.nodes.iter().any(|node| node.file_path == file.path && node.kind != NodeKind::File);
            if let Some(entry) = counts.iter_mut().find(|entry| entry.0 == file.language) {
                entry.1 = entry.1.saturating_sub(1);
                entry.2 = entry.2.saturating_sub(usize::from(parsed));
            }
        }
        for (language, files, parsed) in self.overlay.parsed_file_counts()? {
            match counts.iter_mut().find(|entry| entry.0 == language) {
                Some(entry) => {
                    entry.1 += files;
                    entry.2 += parsed;
                }
                None => counts.push((language, files, parsed)),
            }
        }
        counts.retain(|entry| entry.1 > 0);
        counts.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
        Ok(counts)
    }
}
