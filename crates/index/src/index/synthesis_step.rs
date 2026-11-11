//! `synthesis_step`: callback-edge synthesis after a cold build's resolution.

use super::{IndexResult, ResolutionOutcome};
use ::store::StoreError;

/// Runs `synthesize` once when `result.resolution` is `Ran`; otherwise does nothing. `synthesize` returns the
/// edges synthesis wrote and the store's edge count after it.
///
/// The fork synthesizes callback edges right after a cold build's resolution, best-effort, never failing the index
/// (`4fdda779`, `src/resolution/index.ts`:3225-3245, cold path `src/index.ts`:821-840). It records the written count
/// as `byMethod['callback-synthesis']` (store-ignored duplicates included) and reports `edgesCreated` as the
/// store's edge delta (`src/index.ts`:882-891): here, the edges past the resolution's `counts.edges`. Where the
/// fork drops a failure (its empty catch at `index.ts`:3242-3244), this adds a warning to `result.warnings` and
/// leaves `resolution` and `success` as they were.
pub(crate) fn synthesis_step(
    result: &mut IndexResult,
    synthesize: impl FnOnce() -> Result<(usize, usize), StoreError>,
) {
    let ResolutionOutcome::Ran(run) = &mut result.resolution else {
        return;
    };
    match synthesize() {
        Ok((written, edges_after)) => {
            run.stats.by_method.insert("callback-synthesis".to_string(), written);
            result.edges_created += edges_after.saturating_sub(run.counts.edges);
        }
        Err(e) => result.warnings.push(format!("callback synthesis failed: {e}")),
    }
}
