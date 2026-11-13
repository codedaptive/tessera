//! `edge_flags`: the flags of one candidate row, in fork order.

use super::{missing_import, CandidateRow, FactsCache, SuspectFlag};

/// The fork's `LOW_CONFIDENCE`: an edge below it is flagged low-confidence.
const LOW_CONFIDENCE: f64 = 0.8;

/// std-collision, missing-import, several-definitions (`definitions` is the target's count, > 1) and
/// low-confidence (strictly below 0.8), each when it holds.
pub(crate) fn edge_flags(row: &CandidateRow, definitions: usize, cache: &mut FactsCache) -> Vec<SuspectFlag> {
    let mut flags = Vec::new();
    if cache.facts.is_std_method(&row.target_language, &row.target_name) {
        flags.push(SuspectFlag::StdCollision);
    }
    if missing_import(row, cache) {
        flags.push(SuspectFlag::MissingImport);
    }
    if definitions > 1 {
        flags.push(SuspectFlag::SeveralDefinitions);
    }
    if row.confidence < LOW_CONFIDENCE {
        flags.push(SuspectFlag::LowConfidence);
    }
    flags
}
