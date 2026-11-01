//! `MATCH_PARAMETERS`: the BM25 parameters the Kit builds its impacts with.

use corpus_kit::engine::BM25Parameters;

/// The Kit's score is never used (search-rank recomputes FTS5's bm25), only which documents it returns, and it
/// returns a posting only when its quantized impact is above 0. With `b` 0 the impact of a posting with term
/// frequency `tf` is `idf · tf·(k1+1)/(tf+k1)`, at least `idf` for any `k1 ≥ 0`, so it depends on the term alone,
/// not on the document's length: a long document cannot quantize to 0 where a short one does. `pads_for` keeps the
/// idf itself away from 0. `k1` is FTS5's 1.2; any value works.
pub(super) const MATCH_PARAMETERS: BM25Parameters = BM25Parameters { k1: 1.2, b: 0.0 };
