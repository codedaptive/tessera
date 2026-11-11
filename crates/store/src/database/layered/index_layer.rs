//! `IndexLayer`: a layer's identity and change stamps.

use super::layer_id::LayerId;
use crate::database::base::store_error::StoreError;

/// Which layer this is and how far it has moved on. Read today: `revision` by the search sidecar's freshness checks
/// (crates/index/src/search/check_search.rs, stamp_search.rs; crates/search/src/search/rank/node_catalog_refresh.rs)
/// and `last_indexed_at` by the status tool (crates/tool-status/src/handlers/status/read_status_facts_with_measure.rs).
/// On a single layer each change stamp answers as the `Store` method of the same name.
pub trait IndexLayer {
    /// The layer's identity: its database file.
    fn layer_id(&self) -> LayerId;
    /// Moves on with every committed write transaction (`Store::revision`).
    fn revision(&self) -> Result<u64, StoreError>;
    /// Moves on only when a commit changed index rows (`Store::content_revision`).
    fn content_revision(&self) -> Result<u64, StoreError>;
    /// The greatest file `indexed_at`, or `None` with no files (`Store::last_indexed_at`).
    fn last_indexed_at(&self) -> Result<Option<i64>, StoreError>;
}
