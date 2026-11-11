//! `synthesis_step`: callback-edge synthesis after a cold build's resolution.

use super::{IndexResult, ResolutionOutcome};
use ::store::StoreError;

/// When `result.resolution` is `Ran`, calls `synthesize` once (the edges it wrote), then `edge_count` once (the
/// store's edge count after it) whatever `synthesize` returned; otherwise calls neither and changes nothing. The
/// count is read after a failure too because synthesis writes in chunks and can fail after some have landed: the
/// edges past the resolution's `counts.edges` go into `edges_created` either way.
///
/// The fork synthesizes callback edges right after a cold build's resolution, best-effort, never failing the index
/// (`4fdda779`, `src/resolution/index.ts`:3225-3245, cold path `src/index.ts`:821-840). It records the written count
/// as `byMethod['callback-synthesis']` (store-ignored duplicates included) and reports `edgesCreated` as the
/// store's edge delta (`src/index.ts`:882-891). Where the fork drops a failure (its empty catch at
/// `index.ts`:3242-3244), this adds a warning to `result.warnings`, as it does for a failed edge count, and leaves
/// the resolution's variant and `success` as they were.
pub(crate) fn synthesis_step(
    result: &mut IndexResult,
    synthesize: impl FnOnce() -> Result<usize, StoreError>,
    edge_count: impl FnOnce() -> Result<usize, StoreError>,
) {
    let ResolutionOutcome::Ran(run) = &mut result.resolution else {
        return;
    };
    match synthesize() {
        Ok(written) => {
            run.stats.by_method.insert("callback-synthesis".to_string(), written);
        }
        Err(e) => result.warnings.push(format!("callback synthesis failed: {e}")),
    }
    match edge_count() {
        Ok(edges) => result.edges_created += edges.saturating_sub(run.counts.edges),
        Err(e) => result.warnings.push(format!("callback synthesis edge count failed: {e}")),
    }
}
