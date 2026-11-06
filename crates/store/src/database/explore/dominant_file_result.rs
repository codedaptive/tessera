//! `DominantFileResult`: the dominant useful file and its useful runner-up's in-file edge count.

/// Store-owned ranking/filtering result consumed directly by explore, without tools-side re-ranking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DominantFileResult {
    pub file_path: String,
    pub edge_count: usize,
    /// 0 when there is no second useful file; otherwise its full count, including one below the 20-edge floor.
    pub next_edge_count: usize,
}
