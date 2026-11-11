//! `CONTENT_REVISION_KEY`: the `project_metadata` key the store's content revision counter is kept under.

/// The key of the content revision counter (`Store::content_revision`). The store writes it inside a write
/// transaction whose work changed an index row (`Store::write_transaction`); no fork key has this name. A caller's
/// `set_metadata` under it would be read as the counter.
pub(in crate::database) const CONTENT_REVISION_KEY: &str = "content_revision";
