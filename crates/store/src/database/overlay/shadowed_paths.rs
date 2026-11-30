//! `shadowed_paths`: the paths an overlay hides in its base.

use std::collections::BTreeSet;

use persistence_kit::TypedValue;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

/// The paths `overlay` holds a `files` row for, with the paths its `path_tombstones` delete: the base's file record
/// for each of them is not part of the stack's answer (a file the overlay holds replaces the base's, a tombstoned one
/// is gone), and nor is its content unless the path is a stat path (`stat_paths`).
pub(in crate::database) fn shadowed_paths(overlay: &Store) -> Result<BTreeSet<String>, StoreError> {
    let tombstones = overlay
        .rows()
        .query_projected("path_tombstones", &["path"], None, &[], None, None)
        .map_err(StoreError::Kit)?;
    let mut paths: BTreeSet<String> = tombstones
        .into_iter()
        .filter_map(|row| match row.get("path") {
            Some(TypedValue::Text(path)) => Some(path.clone()),
            _ => None,
        })
        .collect();
    paths.extend(overlay.all_files()?.into_iter().map(|file| file.path));
    Ok(paths)
}
