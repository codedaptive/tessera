//! Whether a writer record is no holder's.

use super::{is_foreign_lock_record_with_identity, read_index_identity, WriterLockInfo};
use std::path::Path;

/// Applies the shared reused-PID and copied-index rules with the root-based legacy identity source.
/// The identity is read only when the record's root and identity fields make a copied index possible.
pub fn is_foreign_lock_record(record: &WriterLockInfo, project_root: &Path) -> bool {
    is_foreign_lock_record_with_identity(record, project_root, None, || read_index_identity(project_root))
}
