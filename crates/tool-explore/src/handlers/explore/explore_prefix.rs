//! A summary slot travels with its prefix, so prepended flow is both budgeted and independent of fixed indices.
pub(crate) struct ExplorePrefix {
    pub lines: Vec<String>,
    pub summary_index: usize,
}
