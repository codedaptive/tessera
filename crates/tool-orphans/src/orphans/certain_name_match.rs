//! `CERTAIN_NAME_MATCH`: the confidence at which a non-call `exact-match` edge is certain (fork orphans.ts
//! `CERTAIN_NAME_MATCH`).

/// A non-call `exact-match` edge at or above this is a high-confidence name match, treated as certain; below it is a
/// guess (multi-candidate matches score 0.4 / 0.7). A call is judged by `is_candidate_edge` instead.
pub const CERTAIN_NAME_MATCH: f64 = 0.9;
