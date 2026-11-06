//! `Candidate`: a node a candidate source offers, before rescoring.

/// A node id and the score its source gave it (`|bm25|`, a LIKE grade, `1/(1+distance)`, 1 for filter-only, or the
/// best score so far for an exact-name supplement). The nodes themselves are read once, for the final list.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    /// The node's id.
    pub id: String,
    /// The source's score.
    pub score: f64,
}
