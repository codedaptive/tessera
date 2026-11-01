//! `SearchReader::corpus_stats`.

use super::refresh_view::refresh_view;
use super::search_reader::SearchReader;
use crate::tools::search::rank::Fts5CorpusStats;

impl SearchReader {
    /// The corpus totals FTS5's bm25() reads, after a generation check (`refresh`): live nodes and their tokens in
    /// all columns, kept by the writer in `search_meta` (the Kit gives no length sum, docs/MOOT-KIT-ISSUES.md item
    /// 13). Padding documents are not counted.
    pub fn corpus_stats(&mut self) -> Result<Fts5CorpusStats, String> {
        let view = refresh_view(
            &self.sidecar,
            self.identity,
            self.rows.as_ref(),
            &mut self.view,
        )?;
        Ok(Fts5CorpusStats {
            rows: view.meta.documents,
            tokens: view.meta.total_tokens,
        })
    }
}
