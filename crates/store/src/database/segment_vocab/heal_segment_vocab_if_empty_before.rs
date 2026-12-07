//! `Store::heal_segment_vocab_if_empty_before`: fill an empty segment vocabulary from the graph's names, running the
//! caller's step first.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::segment_vocab::any_name_has_segment::any_name_has_segment;
use crate::database::segment_vocab::insert_name_segments::insert_name_segments;
use crate::database::segment_vocab::segmentable_names_after::segmentable_names_after;

/// Node rows per rebuild page (at most this many distinct names; fewer when names repeat), each page's names written in
/// one transaction (none for a page where no name gives a segment), which keeps each hold on SQLite's write lock short
/// for readers. The fork pages 2000 distinct names (`BATCH` in `rebuildNameSegmentVocab`, index.ts), which the Kit
/// cannot express without DISTINCT; the rows written are the same.
const REBUILD_PAGE: usize = 2000;

impl Store {
    /// Make the segment vocabulary usable on an index that may never have filled it (the fork's
    /// `healSegmentVocabIfEmpty`, index.ts:2817, with S-162): `Ok(true)` when `name_segment_vocab` has rows already, or
    /// when it was empty and has been rebuilt from the graph here (also when no node has a segmentable name, or no such
    /// name gives a segment: nothing is written); `Ok(false)` when the graph has no nodes, so there is nothing to fill
    /// it from. An error from the first emptiness read answers `Ok(true)`, as the fork's `catch { return false }` there
    /// means "not empty". The caller holds the index lock, so no index or sync writes meanwhile; the store takes no
    /// lock of its own.
    ///
    /// `before_write` is called once, immediately before the write transaction of the first page where a name gives a
    /// segment, so a caller can set a mark of its own before any vocabulary row is written. It is never called when
    /// nothing is written: the vocabulary has rows, the graph has no nodes, no segmentable name gives a segment, or
    /// the first emptiness read errs. Its error stops the heal with nothing written and is returned. A page where no
    /// name gives a segment opens no write transaction, so a heal moves the revision (`Store::revision`; on an overlay
    /// write handle, the overlay's own) only when it writes a vocabulary row.
    ///
    /// The rebuild writes through a writer: this store when it is one; on a reader, a writer this opens at the same
    /// path (`Store::open_writer`) and closes after, on success or error (even when nothing is written), as the fork
    /// opens a connection of its own. It reads the distinct names of segmentable nodes in pages of up to `REBUILD_PAGE`
    /// node rows (`segmentable_names_after`; a page holds fewer names when names repeat) and writes each page's
    /// segments (`insert_name_segments`) in one write transaction when a name gives one, the fork's
    /// `insertNameSegmentsBatch`. On an overlay write handle (`LayeredStore::into_store`) it heals the overlay's own
    /// vocabulary only, never opening a writer and never writing the base
    /// (`LayeredStore::heal_segment_vocab_if_empty`).
    pub fn heal_segment_vocab_if_empty_before(
        &self,
        before_write: impl FnOnce() -> Result<(), StoreError>,
    ) -> Result<bool, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.heal_segment_vocab_if_empty(before_write);
        }
        if !self.is_name_segment_vocab_empty().unwrap_or(false) {
            return Ok(true);
        }
        if self.rows().count("nodes", None).map_err(StoreError::Kit)? == 0 {
            return Ok(false);
        }
        if self.writable {
            rebuild(self, before_write)?;
        } else {
            let writer = Store::open_writer(self.path())?;
            let rebuilt = rebuild(&writer, before_write);
            let closed = writer.close();
            rebuilt.and(closed)?;
        }
        Ok(true)
    }
}

/// Write the segments of every distinct segmentable node name through `writer`, one transaction per page where a
/// name gives a segment, calling `before_write` once before the first.
fn rebuild(writer: &Store, before_write: impl FnOnce() -> Result<(), StoreError>) -> Result<(), StoreError> {
    let mut before_write = Some(before_write);
    let mut after: Option<String> = None;
    loop {
        let names = segmentable_names_after(writer.rows().as_ref(), after.as_deref(), REBUILD_PAGE)?;
        let Some(last) = names.last() else { return Ok(()) };
        if any_name_has_segment(names.iter().map(String::as_str)) {
            if let Some(f) = before_write.take() {
                f()?;
            }
            writer.write_transaction(|rows| names.iter().try_for_each(|name| insert_name_segments(rows, name)))?;
        }
        after = Some(last.clone());
    }
}
