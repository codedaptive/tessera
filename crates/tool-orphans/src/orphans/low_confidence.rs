//! `LOW_CONFIDENCE`: the confidence below which a non-call edge is a guess (fork orphans.ts `LOW_CONFIDENCE`).

/// Below this, a non-call edge is a guess (a call is judged by `is_candidate_edge` instead): 0.7 is the lowest common
/// resolver tier (the single-candidate file-path fallback and the like).
pub const LOW_CONFIDENCE: f64 = 0.7;
