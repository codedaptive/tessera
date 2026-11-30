//! `content_paths`: a batch's `files` paths split into the paths it content-shadows and its stat records.

use std::collections::HashSet;

use super::overlay_base::OverlayBase;
use crate::database::base::store_error::StoreError;
use crate::database::writes::store_batch::StoreBatch;

/// The paths of `batch`'s `files` rows over `base`, split as `(content, stat)`, one entry per row in batch order. A
/// row is content when the batch has nodes at its path, or its `content_hash` differs from `base.file_by_path`'s
/// record there, or the base has no record there; any other row is a stat record. A path with several rows can be in
/// both lists.
pub(in crate::database) fn content_paths<'a>(
    base: &dyn OverlayBase,
    batch: &StoreBatch<'a>,
) -> Result<(Vec<&'a str>, Vec<&'a str>), StoreError> {
    let noded: HashSet<&str> = batch.nodes.iter().map(|node| node.file_path.as_str()).collect();
    let (mut content, mut stat) = (Vec::new(), Vec::new());
    for file in batch.files {
        let same = base.file_by_path(&file.path)?.is_some_and(|held| held.content_hash == file.content_hash);
        if same && !noded.contains(file.path.as_str()) {
            stat.push(file.path.as_str());
        } else {
            content.push(file.path.as_str());
        }
    }
    Ok((content, stat))
}
