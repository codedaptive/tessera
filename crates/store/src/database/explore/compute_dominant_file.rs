//! `compute_dominant_file`: the fork's whole ranked-candidate filter, window and edge floor.

use super::dominant_file_candidates::dominant_file_candidates;
use super::dominant_file_result::DominantFileResult;
use super::is_low_value_file::is_low_value_file;
use crate::store::database::base::store::Store;
use crate::store::database::base::store_error::StoreError;

/// Probe generated flags for 20 ranked paths at a time until two useful files survive. The 20 is a lookup
/// batch size, never a top-N window: tests and generated outputs may outrank both useful files in any number.
pub(in crate::store::database) fn compute_dominant_file(
    store: &Store,
) -> Result<Option<DominantFileResult>, StoreError> {
    let ranked = dominant_file_candidates(store.rows().as_ref())?;
    let mut kept = Vec::with_capacity(2);
    'batches: for batch in ranked.chunks(20) {
        let paths: Vec<_> = batch.iter().map(|(path, _)| path.as_str()).collect();
        let generated = store.generated_paths_among(&paths)?;
        for (path, count) in batch {
            if !is_low_value_file(path, &generated) {
                kept.push((path, *count));
                if kept.len() == 2 {
                    break 'batches;
                }
            }
        }
    }
    let Some((path, count)) = kept.first() else {
        return Ok(None);
    };
    // Fewer than 20 internal edges is not a meaningful core, but the runner-up has no floor of its own.
    if *count < 20 {
        return Ok(None);
    }
    Ok(Some(DominantFileResult {
        file_path: (*path).clone(),
        edge_count: *count,
        next_edge_count: kept.get(1).map_or(0, |(_, count)| *count),
    }))
}
