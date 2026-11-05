//! `retire_docs`: tombstone the live rows a file's re-sync replaces.

use std::collections::BTreeMap;

use persistence_kit::{Column, StoragePredicate, TypedValue};

use super::writer_handles::WriterHandles;
use crate::tools::search::corpus::doc_row::doc_row;
use crate::tools::search::corpus::doc_tier::DocTier;
use crate::tools::search::corpus::row_int::row_int;
use crate::tools::search::corpus::row_text::row_text;
use crate::tools::search::corpus::search_meta::SearchMeta;

/// The most ids one `IN` binds, under SQLite's 32,766 parameters per statement with room for the other terms.
const IN_CHUNK: usize = 30_000;

/// Retire every live node in `file_path` and every live node among `ids` (a node that moved from another file):
/// each row becomes `DocTier::Retired`, a delta posting of it is removed, and its length leaves `meta`'s totals. A
/// base posting stays because readers reload a changed base whole (docs/MOOT-KIT-ISSUES.md item 5); the tombstone
/// makes readers drop it. The live totals stay separate from the Kit's tier counts (item 13 there).
pub(super) fn retire_docs(
    handles: &WriterHandles,
    meta: &mut SearchMeta,
    file_path: &str,
    ids: &[&str],
) -> Result<(), String> {
    let column = |name: &str| Column::new("search_docs", name);
    let live = StoragePredicate::In(
        column("tier"),
        vec![
            TypedValue::Int(DocTier::Base as i64),
            TypedValue::Int(DocTier::Delta as i64),
        ],
    );
    let mut wanted = vec![StoragePredicate::Eq(
        column("file_path"),
        TypedValue::Text(file_path.to_string()),
    )];
    for chunk in ids.chunks(IN_CHUNK) {
        let values = chunk.iter().map(|id| TypedValue::Text(id.to_string()));
        wanted.push(StoragePredicate::In(column("node_id"), values.collect()));
    }
    let mut found = BTreeMap::new();
    for one in wanted {
        let predicate = StoragePredicate::And(vec![live.clone(), one]);
        let rows = handles
            .rows
            .query("search_docs", Some(&predicate), &[], None, None)
            .map_err(|err| format!("search sidecar: reading search_docs: {err}"))?;
        for row in rows {
            let id = row_text(&row, "search_docs", "node_id")?;
            let file = row_text(&row, "search_docs", "file_path")?;
            let length = row_int(&row, "search_docs", "length")?;
            let tier = row_int(&row, "search_docs", "tier")?;
            found.insert(id, (file, length, tier));
        }
    }
    for (id, (file, length, tier)) in found {
        if tier == DocTier::Delta as i64 {
            handles.delta.remove(&id).map_err(|err| {
                format!("search sidecar: removing {id} from the delta tier: {err}")
            })?;
        }
        handles
            .rows
            .upsert(
                "search_docs",
                doc_row(&id, &file, length, DocTier::Retired),
                &["node_id".to_string()],
            )
            .map_err(|err| format!("search sidecar: retiring {id}: {err}"))?;
        meta.documents -= 1;
        meta.total_tokens -= length;
    }
    Ok(())
}
