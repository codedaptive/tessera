//! Keep skipped answers out of the denominator and K-28 within differences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolTally {
    pub tool: String,
    pub compared: usize,
    pub equal: usize,
    pub different: usize,
    pub known: usize,
    pub skipped: usize,
    pub k28: usize,
}
