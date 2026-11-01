//! `SearchWriter::needs_compact`.

use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::search_writer::SearchWriter;
use crate::tools::search::corpus::doc_tier::DocTier;
use crate::tools::search::corpus::read_search_meta::read_search_meta;

/// The delta's bound as a share of the live nodes: the design's ~2% (search-core-design.md, "compact() folds delta
/// into a new base when the delta passes ~2% of N"), in hundredths.
const DELTA_PERCENT: u64 = 2;

/// The fewest rows outside the base that ever call for a compaction. A small corpus's 2% is a handful of nodes, and
/// rebuilding the base for those costs more than the reader's sets they add (`load_tier_sets` reads every such row).
const DELTA_FLOOR: u64 = 1_000;

impl SearchWriter {
    /// Whether the delta tier has outgrown its bound, so the caller should `compact` (between batches, from every
    /// node the store holds): the `search_docs` rows outside the base tier (live in the delta, or retired) number more
    /// than `DELTA_PERCENT` of the live nodes and more than `DELTA_FLOOR`. Those rows are what every reader reloads
    /// when the delta changes, so they, not the delta's postings, are the cost the bound keeps down.
    ///
    /// `false` with no corpus yet, and when the connections are closed (after `discard` or a failed commit: the next
    /// write opens them again, and a rebuild follows a discard anyway). An error is a sidecar read that failed.
    pub fn needs_compact(&self) -> Result<bool, String> {
        let Some(handles) = self.handles.as_ref() else {
            return Ok(false);
        };
        let rows = handles.rows.as_ref();
        let Some(meta) = read_search_meta(rows)? else {
            return Ok(false);
        };
        let not_base = StoragePredicate::Neq(
            Column::new("search_docs", "tier"),
            TypedValue::Int(DocTier::Base as i64),
        );
        let outside = rows
            .count("search_docs", Some(&not_base))
            .map_err(|err| format!("search sidecar: counting the delta: {err}"))?
            as u64;
        let live = u64::try_from(meta.documents).unwrap_or(0);
        Ok(outside > DELTA_FLOOR && outside * 100 > live * DELTA_PERCENT)
    }
}
