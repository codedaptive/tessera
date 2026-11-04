//! `write_base_tables`: replace the sidecar's tables with a rebuild's.

use persistence_kit::{RowStore, StoragePredicate};

use crate::tools::search::corpus::doc_row::doc_row;
use crate::tools::search::corpus::doc_tier::DocTier;
use crate::tools::search::corpus::search_meta::SearchMeta;
use crate::tools::search::corpus::write_search_meta::write_search_meta;

/// In one transaction: every `search_docs` row becomes one `DocTier::Base` row per `(node id, file path, tokens)`
/// of `docs`, and `search_meta` points at base `generation` with the new live corpus totals and a bumped delta
/// generation (the caller empties the delta tier next). Returns the meta written. An error before the commit rolls
/// the transaction back; a failed commit may leave it open (docs/MOOT-KIT-ISSUES.md item 4), so on any error the
/// caller closes `rows`'s connection.
pub(super) fn write_base_tables(
    rows: &dyn RowStore,
    docs: &[(&str, &str, Vec<String>)],
    generation: i64,
    old: SearchMeta,
) -> Result<SearchMeta, String> {
    let failed = |err: &dyn std::fmt::Display| format!("search sidecar: rebuild: {err}");
    rows.begin_transaction().map_err(|err| failed(&err))?;
    let result = (|| {
        rows.delete("search_docs", &StoragePredicate::IsTrue)
            .map_err(|err| failed(&err))?;
        let mut total_tokens = 0;
        for (id, file, tokens) in docs {
            let length = tokens.len() as i64;
            rows.insert("search_docs", doc_row(id, file, length, DocTier::Base))
                .map_err(|err| failed(&err))?;
            total_tokens += length;
        }
        let meta = SearchMeta {
            documents: docs.len() as i64,
            total_tokens,
            base_generation: generation,
            delta_generation: old.delta_generation + 1,
            store_revision: None,
        };
        write_search_meta(rows, &meta)?;
        Ok(meta)
    })();
    match result {
        Ok(meta) => rows
            .commit_transaction()
            .map(|()| meta)
            .map_err(|err| failed(&err)),
        Err(err) => {
            let _ = rows.rollback_transaction();
            Err(err)
        }
    }
}
