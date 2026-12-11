//! `Store::dominant_file`: the complete store-owned dominant-file heuristic, with its reader memo.

use std::sync::atomic::Ordering;
use std::sync::PoisonError;

use super::compute_dominant_file::compute_dominant_file;
use super::dominant_file_result::DominantFileResult;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::FileReads;

impl Store {
    /// The first useful file ranked by in-file edges (descending), then path, with its useful runner-up's count.
    /// None if no useful file reaches 20 edges. Tests, examples and generated files are filtered by the store.
    ///
    /// Only readers retain a revision-keyed memo, including None. Writers always compute, including inside
    /// an open transaction, so a rolled-back read cannot survive as a cached answer. New stores start empty and
    /// reconnect drops the memo. Metadata-only writes and rollbacks leave the graph and its revision unchanged.
    /// The memo lock is held only to read or insert the entry, so a reader computing does not hold up another
    /// reader's memo lookup; two readers that miss at the same revision may both compute the same answer.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`FileReads
    /// for LayeredStore`).
    pub fn dominant_file(&self) -> Result<Option<DominantFileResult>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return FileReads::dominant_file(layer);
        }
        if self.writable {
            return compute_dominant_file(self);
        }
        let memo = || {
            self.dominant_file_memo
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
        };
        loop {
            let generation = self.memo_generation.load(Ordering::SeqCst);
            let revision = self.revision()?;
            if let Some((stamp, value)) = &*memo() {
                if *stamp == revision {
                    return Ok(value.clone());
                }
            }
            let value = compute_dominant_file(self)?;
            #[cfg(test)]
            super::memo_build_hook::run_memo_build_hook();
            // The Kit splits the aggregate and flag probes into reads. Do not retain a mixed-commit answer:
            // retry when a writer committed between the first revision read and the completed computation.
            if self.revision()? == revision {
                let mut memo = memo();
                // A reconnect since this read began has dropped the memo; this answer must not refill it.
                if self.memo_generation.load(Ordering::SeqCst) == generation {
                    *memo = Some((revision, value.clone()));
                }
                return Ok(value);
            }
        }
    }
}
