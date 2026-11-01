//! `add_terms`: record tokens in `search_terms`.

use std::collections::BTreeMap;

use persistence_kit::{RowStore, TypedValue};

/// Add each of `terms` to `search_terms`; a term already there stays as it is.
pub(super) fn add_terms<'a>(
    rows: &dyn RowStore,
    terms: impl IntoIterator<Item = &'a String>,
) -> Result<(), String> {
    for term in terms {
        let values = BTreeMap::from([("term".to_string(), TypedValue::Text(term.clone()))]);
        rows.upsert("search_terms", values, &["term".to_string()])
            .map_err(|err| format!("search sidecar: adding term {term:?}: {err}"))?;
    }
    Ok(())
}
