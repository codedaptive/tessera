//! `Store::has_synthesized_edges_touching_file`: whether a file takes part in any synthesized edge.

use std::collections::BTreeSet;

use persistence_kit::TypedValue;
use serde_json::Value;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::layered::SyncReads;
use crate::database::query::text_eq::text_eq;
use crate::database::synthesis::synthesized_edges::synthesized_edges;

impl Store {
    /// True when a synthesized edge (`is_synthesized`) has its source or its target among the nodes of `path`, or
    /// was registered in `path`: its metadata's `registeredAt` is a string `s` with `"{path}:" <= s < "{path};"`
    /// in byte order, so `src/wire.rs:12` matches `src/wire.rs` and `src/wire.rsx:3` does not. A `registeredAt`
    /// that is not a string never matches. The fork's `hasSynthesizedEdgesTouchingFile` (fork 4fdda779,
    /// `src/db/queries.ts`), which a sync asks before a file's rows are replaced or deleted.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view (`SyncReads for
    /// LayeredStore`).
    pub fn has_synthesized_edges_touching_file(&self, path: &str) -> Result<bool, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return SyncReads::has_synthesized_edges_touching_file(layer, path);
        }
        let rows = self.rows();
        let nodes = rows
            .query_projected("nodes", &["id"], Some(&text_eq("nodes", "file_path", path)), &[], None, None)
            .map_err(StoreError::Kit)?;
        let ids: BTreeSet<&str> = nodes
            .iter()
            .filter_map(|row| match row.get("id") {
                Some(TypedValue::Text(id)) => Some(id.as_str()),
                _ => None,
            })
            .collect();
        let (low, high) = (format!("{path}:"), format!("{path};"));
        Ok(synthesized_edges(rows.as_ref(), &["source", "target", "metadata"])?
            .iter()
            .any(|edge| {
                let endpoint =
                    |column| matches!(edge.get(column), Some(TypedValue::Text(id)) if ids.contains(id.as_str()));
                endpoint("source")
                    || endpoint("target")
                    || matches!(edge.get("metadata"), Some(TypedValue::Text(metadata))
                        if registered_at(metadata).is_some_and(|site| site >= low && site < high))
            }))
    }
}

/// The metadata's top-level `registeredAt` when it is a JSON string.
fn registered_at(metadata: &str) -> Option<String> {
    match serde_json::from_str::<Value>(metadata).ok()?.get("registeredAt")? {
        Value::String(site) => Some(site.clone()),
        _ => None,
    }
}
