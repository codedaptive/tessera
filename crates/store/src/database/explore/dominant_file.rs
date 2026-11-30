//! `Store::dominant_file`: the complete store-owned dominant-file heuristic, with the S-16 reader memo.

use super::compute_dominant_file::compute_dominant_file;
use super::dominant_file_result::DominantFileResult;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;

impl Store {
    /// The first useful file ranked by in-file edges (descending), then path, with its useful runner-up's count.
    /// None if no useful file reaches 20 edges. Tests, examples and generated files are filtered by the store.
    ///
    /// S-16: only readers retain a revision-keyed memo, including None. Writers always compute, including inside
    /// an open transaction, so a rolled-back read cannot survive as a cached answer. New stores start empty and
    /// reconnect drops the memo. Metadata-only writes and rollbacks leave the graph and its revision unchanged.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`FileReads
    /// for LayeredStore`).
    pub fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::dominant_file(layer);
        }
        if self.writable {
            return compute_dominant_file(self);
        }
        let mut memo = self
            .dominant_file_memo
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        loop {
            let revision = self.revision()?;
            if let Some((stamp, value)) = &*memo {
                if *stamp == revision {
                    return Ok(value.clone());
                }
            }
            let value = compute_dominant_file(self)?;
            // The Kit splits the aggregate and flag probes into reads. Do not retain a mixed-commit answer:
            // retry when a writer committed between the first revision read and the completed computation.
            if self.revision()? == revision {
                *memo = Some((revision, value.clone()));
                return Ok(value);
            }
        }
    }
}
