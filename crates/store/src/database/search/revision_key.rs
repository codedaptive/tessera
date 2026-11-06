//! `REVISION_KEY`: the `project_metadata` key the store's revision counter is kept under.

/// The key of the revision counter (`Store::revision`). The store writes it inside each write transaction
/// (`bump_revision`); no fork key has this name. A caller's `set_metadata` under it would be read as the counter.
pub(in crate::store::database) const REVISION_KEY: &str = "revision";
