//! `NestedIntervals::new`: the fork's `new NestedIntervals()`.

use super::NestedIntervals;

impl<T> NestedIntervals<T> {
    /// No intervals.
    pub(crate) fn new() -> Self {
        Self { opens: Vec::new(), closes: Vec::new(), parents: Vec::new(), values: Vec::new() }
    }
}
